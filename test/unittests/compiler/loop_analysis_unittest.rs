// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/loop-analysis-unittest.cc

use std::ptr;
use crate::lib::algorithm::find;
use crate::lib::memory::{
    UniquePtrLoopAnalysisTestLaEdgeMatrix1Test, UniquePtrLoopAnalysisTestLaEdgeMatrix2_0Test,
    UniquePtrLoopAnalysisTestLaEdgeMatrix2_1Test, UniquePtrLoopAnalysisTestLaEdgeMatrix2_2Test,
    UniquePtrLoopAnalysisTestLaEdgeMatrix2_3Test, UniquePtrLoopAnalysisTestLaEdgeMatrix2_4Test,
    UniquePtrLoopAnalysisTestLaEdgeMatrix3_0Test, UniquePtrLoopAnalysisTestLaEdgeMatrix3_1Test,
    UniquePtrLoopAnalysisTestLaEdgeMatrix3_2Test, UniquePtrLoopAnalysisTestLaEdgeMatrix3_3Test,
    UniquePtrLoopAnalysisTestLaEdgeMatrix3_4Test, UniquePtrLoopAnalysisTestLaEdgeMatrix3_5Test,
    UniquePtrLoopAnalysisTestLaLoop1Test, UniquePtrLoopAnalysisTestLaLoop1cTest, UniquePtrLoopAnalysisTestLaLoop1dTest,
    UniquePtrLoopAnalysisTestLaLoop1eTest, UniquePtrLoopAnalysisTestLaLoop1phiTest,
    UniquePtrLoopAnalysisTestLaLoop2Test, UniquePtrLoopAnalysisTestLaLoop2cTest,
    UniquePtrLoopAnalysisTestLaLoop2ccTest, UniquePtrLoopAnalysisTestLaManyChained30Test,
    UniquePtrLoopAnalysisTestLaManyChained31Test, UniquePtrLoopAnalysisTestLaManyChained32Test,
    UniquePtrLoopAnalysisTestLaManyChained33Test, UniquePtrLoopAnalysisTestLaManyChained34Test,
    UniquePtrLoopAnalysisTestLaManyChained62Test, UniquePtrLoopAnalysisTestLaManyChained63Test,
    UniquePtrLoopAnalysisTestLaManyChained64Test, UniquePtrLoopAnalysisTestLaManyNested30Test,
    UniquePtrLoopAnalysisTestLaManyNested31Test, UniquePtrLoopAnalysisTestLaManyNested32Test,
    UniquePtrLoopAnalysisTestLaManyNested33Test, UniquePtrLoopAnalysisTestLaManyNested34Test,
    UniquePtrLoopAnalysisTestLaManyNested62Test, UniquePtrLoopAnalysisTestLaManyNested63Test,
    UniquePtrLoopAnalysisTestLaManyNested64Test, UniquePtrLoopAnalysisTestLaMultipleBackedge1Test,
    UniquePtrLoopAnalysisTestLaMultipleExit1Test, UniquePtrLoopAnalysisTestLaNestedLoop1Test,
    UniquePtrLoopAnalysisTestLaNestedLoop1cTest, UniquePtrLoopAnalysisTestLaNestedLoop1xTest,
    UniquePtrLoopAnalysisTestLaNestedLoop2Test, UniquePtrLoopAnalysisTestLaNestedLoop3Test,
    UniquePtrLoopAnalysisTestLaNestedLoop3cTest, UniquePtrLoopAnalysisTestLaPhiTangleTest, allocator, make_unique,
};
use crate::lib::ostream::shl_3;
use crate::lib::string::string;
use crate::src::base::flags::Flags;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::{check, check_2, check_eq, check_ne};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::loop_analysis::{LoopFinder, LoopTree, LoopTreeLoop};
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_graph_visualizer::AsRPO;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_loop_analysis_test;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub static INT_ADD: rt::Global<Operator> = rt::Global::zeroed();

pub unsafe fn start_int_add() {
    INT_ADD.p().construct(
        IrOpcodeValue::Int32Add as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Pure),
        c"Int32Add".p(),
        2,
        0,
        0,
        1,
        0,
        0,
    );
}

pub static INT_LT: rt::Global<Operator> = rt::Global::zeroed();

pub unsafe fn start_int_lt() {
    INT_LT.p().construct(
        IrOpcodeValue::Int32LessThan as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Pure),
        c"Int32LessThan".p(),
        2,
        0,
        0,
        1,
        0,
        0,
    );
}

pub static STORE: rt::Global<Operator> = rt::Global::zeroed();

pub unsafe fn start_store() {
    STORE.p().construct(
        IrOpcodeValue::Store as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"Store".p(),
        1,
        1,
        1,
        0,
        1,
        0,
    );
}

pub const NUM_LEAFS: i32 = 4;

/// A helper for all tests dealing with LoopFinder.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopFinderTester {
    pub isolate: Ptr<Isolate>,
    pub zone: Ptr<Zone>,
    pub tick_counter: TickCounter,
    pub common: CommonOperatorBuilder,
    pub graph: TFGraph,
    pub jsgraph: JSGraph,
    pub start: Ptr<Node>,
    pub end: Ptr<Node>,
    pub p0: Ptr<Node>,
    pub zero: Ptr<Node>,
    pub one: Ptr<Node>,
    pub half: Ptr<Node>,
    pub self_: Ptr<Node>,
    pub dead: Ptr<Node>,
    pub leaf: [Ptr<Node>; NUM_LEAFS as usize],
    pub loop_tree: Ptr<LoopTree>,
}

impl LoopFinderTester {
    #[inline]
    pub unsafe fn destroy(&self) { self.jsgraph.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().tick_counter = TickCounter::new();
        self.common.construct(zone);
        self.graph.construct(zone);
        self.jsgraph.construct(isolate, self.graph.p(), self.common.p(), Ptr::null(), Ptr::null(), Ptr::null());
        self.m().start = self.graph.new_node_2(self.common.start(1));
        self.m().end = self.graph.new_node_with_node(self.common.end(1), self.start);
        self.m().p0 = self.graph.new_node_with_node(self.common.parameter(0, Ptr::null()), self.start);
        self.m().zero = self.jsgraph.int32_constant(0);
        self.m().one = self.jsgraph.one_constant().to_node_ptr();
        self.m().half = self.jsgraph.constant_no_hole(0.5);
        self.m().self_ = self.graph.new_node_2(self.common.int32_constant(-1430532899));
        self.m().dead = self.graph.new_node_2(self.common.dead());
        self.m().loop_tree = Ptr::null();
        self.graph.set_end(self.end);
        self.graph.set_start(self.start);
        self.m().leaf[0] = self.zero;
        self.m().leaf[1] = self.one;
        self.m().leaf[2] = self.half;
        self.m().leaf[3] = self.p0;
    }

    #[inline]
    pub unsafe fn op(&self, count: i32, effect: bool) -> Ptr<Operator> {
        if effect { self.common.effect_phi(count) } else { self.common.phi(MachineRepresentation::Tagged, count) }
    }

    #[inline]
    pub unsafe fn return_(&self, val: Ptr<Node>, effect: Ptr<Node>, control: Ptr<Node>) -> Ptr<Node> {
        let ret_ = self.graph.new_node_with_4_nodes(self.common.return_(1), self.zero, val, effect, control);
        self.end.replace_input(0, ret_);
        ret_
    }

    #[inline]
    pub unsafe fn get_loop_tree(&self) -> Ptr<LoopTree> {
        if self.loop_tree.is_null() {
            if V8_FLAGS.trace_turbo_graph.to_value() {
                rt::object!(t = StdoutStream::construct());
                shl_3::<_, Ptr<AsRPO>>(t, Ptr::to(&mut AsRPO::new(self.graph.p())));
            }
            rt::object!(zone = Zone::construct(self.isolate.allocator(), c"GetLoopTree".p()));
            self.m().loop_tree = LoopFinder::build_loop_tree(self.graph.p(), self.tick_counter.p(), zone);
        }
        self.loop_tree
    }

    #[inline]
    pub unsafe fn check_loop(&self, header: Ptr<Ptr<Node>>, header_count: i32, body: Ptr<Ptr<Node>>, body_count: i32) {
        let tree = self.get_loop_tree();
        let loop_ = tree.containing_loop(*header.add(0));
        check_2!(loop_, c"loop");
        check!(header_count == loop_.header_size() as i32, c"header_count == static_cast<int>(loop->HeaderSize())");
        for i in 0..header_count {
            // Each header node should be in the loop.
            check_eq!(
                loop_,
                tree.containing_loop(*header.offset(i as isize)),
                c"loop == tree->ContainingLoop(header[i])"
            );
            self.check_range_contains(tree.header_nodes(loop_), *header.offset(i as isize));
        }
        check_eq!(body_count, loop_.body_size() as i32, c"body_count == static_cast<int>(loop->BodySize())");
        // TODO(turbofan): O(n^2) set equivalence in this test.
        for i in 0..body_count {
            // Each body node should be contained in the loop.
            check!(tree.contains(loop_, *body.offset(i as isize)), c"tree->Contains(loop, body[i])");
            self.check_range_contains(tree.body_nodes(loop_), *body.offset(i as isize));
        }
    }

    #[inline]
    pub unsafe fn check_range_contains(&self, range: iterator_range<Ptr<Ptr<Node>>>, node: Ptr<Node>) {
        check_ne!(
            range.end_2(),
            find::<_, _, *mut Node>(range.begin_2(), range.end_2(), node.p()),
            c"range.end() != std::find(range.begin(), range.end(), node)"
        );
    }

    #[inline]
    pub unsafe fn check_nested_loops(&self, chain: Ptr<Ptr<Node>>, chain_count: i32) {
        let tree = self.get_loop_tree();
        for i in 0..chain_count {
            let header = *chain.offset(i as isize);
            // Each header should be in a loop.
            let loop_ = tree.containing_loop(header);
            check_2!(loop_, c"loop");
            // Check parentage.
            let parent: Ptr<LoopTreeLoop> =
                if i == 0 { Ptr::null() } else { tree.containing_loop(*chain.offset((i - 1) as isize)) };
            check_eq!(parent, loop_.parent(), c"parent == loop->parent()");
            let mut j = i - 1;
            while j >= 0 {
                // This loop should be nested inside all the outer loops.
                let outer_header = *chain.offset(j as isize);
                let outer = tree.containing_loop(outer_header);
                check!(tree.contains(outer, header), c"tree->Contains(outer, header)");
                check!(!tree.contains(loop_, outer_header), c"!tree->Contains(loop, outer_header)");
                j -= 1;
            }
        }
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }
}

impl rt::Destroy for LoopFinderTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoopFinderTester) { LoopFinderTester::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct While {
    pub t: Ptr<LoopFinderTester>,
    pub branch: Ptr<Node>,
    pub if_true: Ptr<Node>,
    pub exit: Ptr<Node>,
    pub loop_: Ptr<Node>,
}

impl While {
    #[inline]
    pub unsafe fn construct(&self, r: Ptr<LoopFinderTester>, cond: Ptr<Node>) {
        self.m().t = r;
        self.m().loop_ = self.t.graph.new_node_with_2_nodes(
            self.t.common.loop_(2, Ptr::to(&mut FeedbackSource::new())),
            self.t.start,
            self.t.start,
        );
        self.m().branch = self.t.graph.new_node_with_2_nodes(
            self.t.common.branch(BranchHint::None, BranchSemantics::Unspecified),
            cond,
            self.loop_,
        );
        self.m().if_true = self.t.graph.new_node_with_node(self.t.common.if_true(), self.branch);
        self.m().exit = self.t.graph.new_node_with_node(self.t.common.if_false(), self.branch);
        self.loop_.replace_input(1, self.if_true);
    }

    #[inline]
    pub unsafe fn chain(&self, control: Ptr<Node>) { self.loop_.replace_input(0, control); }

    #[inline]
    pub unsafe fn nest(&self, that: Ptr<Self>) {
        that.loop_.replace_input(1, self.exit);
        self.loop_.replace_input(0, that.if_true);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Counter {
    pub base: Ptr<Node>,
    pub inc: Ptr<Node>,
    pub phi: Ptr<Node>,
    pub add: Ptr<Node>,
}

impl Counter {
    #[inline]
    pub unsafe fn new(w: Ptr<While>, b: i32, k: i32) -> Self {
        let this = Self {
            base: w.t.jsgraph.int32_constant(b),
            inc: w.t.jsgraph.int32_constant(k),
            phi: Ptr::null(),
            add: Ptr::null(),
        };
        this.build(w);
        this
    }

    #[inline]
    pub unsafe fn with_base(w: Ptr<While>, b: Ptr<Node>, k: Ptr<Node>) -> Self {
        let this = Self { base: b, inc: k, phi: Ptr::null(), add: Ptr::null() };
        this.build(w);
        this
    }

    #[inline]
    pub unsafe fn build(&self, w: Ptr<While>) {
        self.m().phi = w.t.graph.new_node_with_3_nodes(w.t.op(2, false), self.base, self.base, w.loop_);
        self.m().add = w.t.graph.new_node_with_2_nodes(INT_ADD.p(), self.phi, self.inc);
        self.phi.replace_input(1, self.add);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreLoop {
    pub base: Ptr<Node>,
    pub val: Ptr<Node>,
    pub phi: Ptr<Node>,
    pub store: Ptr<Node>,
}

impl StoreLoop {
    #[inline]
    pub unsafe fn new(w: Ptr<While>) -> Self {
        let this =
            Self { base: w.t.graph.start(), val: w.t.jsgraph.int32_constant(13), phi: Ptr::null(), store: Ptr::null() };
        this.build(w);
        this
    }

    #[inline]
    pub unsafe fn build(&self, w: Ptr<While>) {
        self.m().phi = w.t.graph.new_node_with_3_nodes(w.t.op(2, true), self.base, self.base, w.loop_);
        self.m().store = w.t.graph.new_node_with_3_nodes(STORE.p(), self.val, self.phi, w.loop_);
        self.phi.replace_input(1, self.store);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(LoopAnalysisTest, base: TestWithIsolateAndZone);

impl LoopAnalysisTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }

    #[inline]
    pub unsafe fn run_edge_matrix2(&self, i: i32) {
        check!(i >= 0 && i < 5, c"i >= 0 && i < 5");
        for j in 0..5i32 {
            for k in 0..5i32 {
                rt::object!(t = LoopFinderTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
                let p1 = t.jsgraph.int32_constant(11);
                let p2 = t.jsgraph.int32_constant(22);
                let p3 = t.jsgraph.int32_constant(33);
                // outer loop.
                let loop1 = t.graph.new_node_with_2_nodes(
                    t.common.loop_(2, Ptr::to(&mut FeedbackSource::new())),
                    t.start,
                    t.start,
                );
                let phi1 =
                    t.graph.new_node_with_3_nodes(t.common.phi(MachineRepresentation::Word32, 2), t.one, p1, loop1);
                let cond1 = t.graph.new_node_with_2_nodes(INT_ADD.p(), phi1, t.one);
                let branch1 = t.graph.new_node_with_2_nodes(
                    t.common.branch(BranchHint::None, BranchSemantics::Unspecified),
                    cond1,
                    loop1,
                );
                let if_true1 = t.graph.new_node_with_node(t.common.if_true(), branch1);
                let exit1 = t.graph.new_node_with_node(t.common.if_false(), branch1);
                // inner loop.
                let loop2 = t.graph.new_node_with_2_nodes(
                    t.common.loop_(2, Ptr::to(&mut FeedbackSource::new())),
                    if_true1,
                    t.start,
                );
                let phi2 =
                    t.graph.new_node_with_3_nodes(t.common.phi(MachineRepresentation::Word32, 2), t.one, p2, loop2);
                let cond2 = t.graph.new_node_with_2_nodes(INT_ADD.p(), phi2, p3);
                let branch2 = t.graph.new_node_with_2_nodes(
                    t.common.branch(BranchHint::None, BranchSemantics::Unspecified),
                    cond2,
                    loop2,
                );
                let if_true2 = t.graph.new_node_with_node(t.common.if_true(), branch2);
                let exit2 = t.graph.new_node_with_node(t.common.if_false(), branch2);
                loop2.replace_input(1, if_true2);
                loop1.replace_input(1, exit2);
                let zero = t.graph.new_node_2(t.common.int32_constant(0));
                let ret_ = t.graph.new_node_with_4_nodes(t.common.return_(1), zero, phi1, t.start, exit1);
                t.graph.set_end(ret_);
                let mut choices: [Ptr<Node>; 5] = [p1, phi1, cond1, phi2, cond2];
                p1.replace_uses(*choices.p().cast::<Ptr<Node>>().offset(i as isize));
                p2.replace_uses(*choices.p().cast::<Ptr<Node>>().offset(j as isize));
                p3.replace_uses(*choices.p().cast::<Ptr<Node>>().offset(k as isize));
                let mut header1: [Ptr<Node>; 2] = [loop1, phi1];
                let mut body1: [Ptr<Node>; 9] =
                    [cond1, branch1, if_true1, exit2, loop2, phi2, cond2, branch2, if_true2];
                t.check_loop(header1.p().cast(), 2, body1.p().cast(), 9);
                let mut header2: [Ptr<Node>; 2] = [loop2, phi2];
                let mut body2: [Ptr<Node>; 3] = [cond2, branch2, if_true2];
                t.check_loop(header2.p().cast(), 2, body2.p().cast(), 3);
                let mut chain: [Ptr<Node>; 2] = [loop1, loop2];
                t.check_nested_loops(chain.p().cast(), 2);
            }
        }
    }

    /// Generates a triply-nested loop with extra edges between the phis and
    /// conditions according to the edge choice parameters.
    #[inline]
    pub unsafe fn run_edge_matrix3(
        &self,
        c1a: i32,
        c1b: i32,
        c1c: i32,
        c2a: i32,
        c2b: i32,
        c2c: i32,
        c3a: i32,
        c3b: i32,
        c3c: i32,
    ) {
        // line break
        rt::object!(t = LoopFinderTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let p1a = t.jsgraph.int32_constant(11);
        let p1b = t.jsgraph.int32_constant(22);
        let p1c = t.jsgraph.int32_constant(33);
        let p2a = t.jsgraph.int32_constant(44);
        let p2b = t.jsgraph.int32_constant(55);
        let p2c = t.jsgraph.int32_constant(66);
        let p3a = t.jsgraph.int32_constant(77);
        let p3b = t.jsgraph.int32_constant(88);
        let p3c = t.jsgraph.int32_constant(99);
        // L1 depth = 0
        let loop1 =
            t.graph.new_node_with_2_nodes(t.common.loop_(2, Ptr::to(&mut FeedbackSource::new())), t.start, t.start);
        let phi1 = t.graph.new_node_with_3_nodes(t.common.phi(MachineRepresentation::Word32, 2), p1a, p1c, loop1);
        let cond1 = t.graph.new_node_with_2_nodes(INT_ADD.p(), phi1, p1b);
        let branch1 = t.graph.new_node_with_2_nodes(
            t.common.branch(BranchHint::None, BranchSemantics::Unspecified),
            cond1,
            loop1,
        );
        let if_true1 = t.graph.new_node_with_node(t.common.if_true(), branch1);
        let exit1 = t.graph.new_node_with_node(t.common.if_false(), branch1);
        // L2 depth = 1
        let loop2 =
            t.graph.new_node_with_2_nodes(t.common.loop_(2, Ptr::to(&mut FeedbackSource::new())), if_true1, t.start);
        let phi2 = t.graph.new_node_with_3_nodes(t.common.phi(MachineRepresentation::Word32, 2), p2a, p2c, loop2);
        let cond2 = t.graph.new_node_with_2_nodes(INT_ADD.p(), phi2, p2b);
        let branch2 = t.graph.new_node_with_2_nodes(
            t.common.branch(BranchHint::None, BranchSemantics::Unspecified),
            cond2,
            loop2,
        );
        let if_true2 = t.graph.new_node_with_node(t.common.if_true(), branch2);
        let exit2 = t.graph.new_node_with_node(t.common.if_false(), branch2);
        // L3 depth = 2
        let loop3 =
            t.graph.new_node_with_2_nodes(t.common.loop_(2, Ptr::to(&mut FeedbackSource::new())), if_true2, t.start);
        let phi3 = t.graph.new_node_with_3_nodes(t.common.phi(MachineRepresentation::Word32, 2), p3a, p3c, loop3);
        let cond3 = t.graph.new_node_with_2_nodes(INT_ADD.p(), phi3, p3b);
        let branch3 = t.graph.new_node_with_2_nodes(
            t.common.branch(BranchHint::None, BranchSemantics::Unspecified),
            cond3,
            loop3,
        );
        let if_true3 = t.graph.new_node_with_node(t.common.if_true(), branch3);
        let exit3 = t.graph.new_node_with_node(t.common.if_false(), branch3);
        loop3.replace_input(1, if_true3);
        loop2.replace_input(1, exit3);
        loop1.replace_input(1, exit2);
        let zero = t.graph.new_node_2(t.common.int32_constant(0));
        let ret_ = t.graph.new_node_with_4_nodes(t.common.return_(1), zero, phi1, t.start, exit1);
        t.graph.set_end(ret_);
        // Mutate the graph according to the edge choices.

        let mut o1: [Ptr<Node>; 1] = [t.one];
        let mut o2: [Ptr<Node>; 3] = [t.one, phi1, cond1];
        let mut o3: [Ptr<Node>; 5] = [t.one, phi1, cond1, phi2, cond2];
        p1a.replace_uses(*o1.p().cast::<Ptr<Node>>().offset(c1a as isize));
        p1b.replace_uses(*o1.p().cast::<Ptr<Node>>().offset(c1b as isize));
        p2a.replace_uses(*o2.p().cast::<Ptr<Node>>().offset(c2a as isize));
        p2b.replace_uses(*o2.p().cast::<Ptr<Node>>().offset(c2b as isize));
        p3a.replace_uses(*o3.p().cast::<Ptr<Node>>().offset(c3a as isize));
        p3b.replace_uses(*o3.p().cast::<Ptr<Node>>().offset(c3b as isize));
        let mut l2: [Ptr<Node>; 4] = [phi1, cond1, phi2, cond2];
        let mut l3: [Ptr<Node>; 6] = [phi1, cond1, phi2, cond2, phi3, cond3];
        p1c.replace_uses(*l2.p().cast::<Ptr<Node>>().offset(c1c as isize));
        p2c.replace_uses(*l3.p().cast::<Ptr<Node>>().offset(c2c as isize));
        p3c.replace_uses(*l3.p().cast::<Ptr<Node>>().offset(c3c as isize));
        // Run the tests and verify loop structure.

        let mut chain: [Ptr<Node>; 3] = [loop1, loop2, loop3];
        t.check_nested_loops(chain.p().cast(), 3);
        let mut header1: [Ptr<Node>; 2] = [loop1, phi1];
        let mut body1: [Ptr<Node>; 15] = [
            cond1, branch1, if_true1, exit2, loop2, phi2, cond2, branch2, if_true2, exit3, loop3, phi3, cond3, branch3,
            if_true3,
        ];
        t.check_loop(header1.p().cast(), 2, body1.p().cast(), 15);
        let mut header2: [Ptr<Node>; 2] = [loop2, phi2];
        let mut body2: [Ptr<Node>; 9] = [cond2, branch2, if_true2, exit3, loop3, phi3, cond3, branch3, if_true3];
        t.check_loop(header2.p().cast(), 2, body2.p().cast(), 9);
        let mut header3: [Ptr<Node>; 2] = [loop3, phi3];
        let mut body3: [Ptr<Node>; 3] = [cond3, branch3, if_true3];
        t.check_loop(header3.p().cast(), 2, body3.p().cast(), 3);
    }

    /// Runs all combinations with a fixed {i}.
    #[inline]
    pub unsafe fn run_edge_matrix3_i(&self, i: i32) {
        for a in 0..1i32 {
            for b in 0..1i32 {
                for c in 0..4i32 {
                    for d in 0..3i32 {
                        for e in 0..3i32 {
                            for f in 0..6i32 {
                                for g in 0..5i32 {
                                    for h in 0..5i32 {
                                        self.run_edge_matrix3(a, b, c, d, e, f, g, h, i);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn run_many_chained_loops_i(&self, count: i32) {
        rt::object!(t = LoopFinderTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let nodes = t.zone().allocate_array::<Ptr<Node>>(count.wrapping_mul(4) as usize);
        let _11 = t.jsgraph.int32_constant(11);
        let _12 = t.jsgraph.int32_constant(12);
        let mut last = t.start;
        // Build loops.
        for i in 0..count {
            let loop_ =
                t.graph.new_node_with_2_nodes(t.common.loop_(2, Ptr::to(&mut FeedbackSource::new())), last, t.start);
            let phi = t.graph.new_node_with_3_nodes(t.common.phi(MachineRepresentation::Word32, 2), _11, _12, loop_);
            let branch = t.graph.new_node_with_2_nodes(
                t.common.branch(BranchHint::None, BranchSemantics::Unspecified),
                phi,
                loop_,
            );
            let if_true = t.graph.new_node_with_node(t.common.if_true(), branch);
            let exit = t.graph.new_node_with_node(t.common.if_false(), branch);
            loop_.replace_input(1, if_true);
            *nodes.offset(i.wrapping_mul(4) as isize).m() = loop_;
            *nodes.offset(i.wrapping_mul(4).wrapping_add(1) as isize).m() = phi;
            *nodes.offset(i.wrapping_mul(4).wrapping_add(2) as isize).m() = branch;
            *nodes.offset(i.wrapping_mul(4).wrapping_add(3) as isize).m() = if_true;
            last = exit;
        }
        let zero = t.graph.new_node_2(t.common.int32_constant(0));
        let ret_ = t.graph.new_node_with_4_nodes(t.common.return_(1), zero, t.p0, t.start, last);
        t.graph.set_end(ret_);
        // Verify loops.
        for i in 0..count {
            t.check_loop(
                nodes.offset(i.wrapping_mul(4) as isize),
                2,
                nodes.offset(i.wrapping_mul(4) as isize).add(2),
                2,
            );
        }
    }

    #[inline]
    pub unsafe fn run_many_nested_loops_i(&self, count: i32) {
        rt::object!(t = LoopFinderTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let nodes = t.zone().allocate_array::<Ptr<Node>>(count.wrapping_mul(5) as usize);
        let _11 = t.jsgraph.int32_constant(11);
        let _12 = t.jsgraph.int32_constant(12);
        let mut outer: Ptr<Node> = Ptr::null();
        let mut entry = t.start;
        // Build loops.
        let zero = t.graph.new_node_2(t.common.int32_constant(0));
        for i in 0..count {
            let loop_ =
                t.graph.new_node_with_2_nodes(t.common.loop_(2, Ptr::to(&mut FeedbackSource::new())), entry, t.start);
            let phi = t.graph.new_node_with_3_nodes(t.common.phi(MachineRepresentation::Word32, 2), _11, _12, loop_);
            let branch = t.graph.new_node_with_2_nodes(
                t.common.branch(BranchHint::None, BranchSemantics::Unspecified),
                phi,
                loop_,
            );
            let if_true = t.graph.new_node_with_node(t.common.if_true(), branch);
            let exit = t.graph.new_node_with_node(t.common.if_false(), branch);
            *nodes.offset(i.wrapping_mul(5) as isize).m() = exit; // outside
            *nodes.offset(i.wrapping_mul(5).wrapping_add(1) as isize).m() = loop_; // header
            *nodes.offset(i.wrapping_mul(5).wrapping_add(2) as isize).m() = phi; // header
            *nodes.offset(i.wrapping_mul(5).wrapping_add(3) as isize).m() = branch; // body
            *nodes.offset(i.wrapping_mul(5).wrapping_add(4) as isize).m() = if_true; // body
            if !outer.is_null() {
                // inner loop.
                outer.replace_input(1, exit);
            } else {
                // outer loop.
                let ret_ = t.graph.new_node_with_4_nodes(t.common.return_(1), zero, t.p0, t.start, exit);
                t.graph.set_end(ret_);
            }
            outer = loop_;
            entry = if_true;
        }
        outer.replace_input(1, entry); // innermost loop.
        // Verify loops.
        for i in 0..count {
            let k = i.wrapping_mul(5);
            t.check_loop(
                nodes.offset(k as isize).add(1),
                2,
                nodes.offset(k as isize).add(3),
                count.wrapping_mul(5).wrapping_sub(k).wrapping_sub(3),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest),
    pub delete: unsafe fn(*mut LoopAnalysisTest),
    pub set_up: unsafe fn(*mut LoopAnalysisTest),
    pub tear_down: unsafe fn(*mut LoopAnalysisTest),
    pub test_body: unsafe fn(*mut LoopAnalysisTest),
    pub setup: unsafe fn(*mut LoopAnalysisTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_VTABLE: rt::Const<(rt::VTable<LoopAnalysisTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestVtable {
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
pub struct LoopAnalysisTestLaLoop1Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaLoop1Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaLoop1Test {
    pub unsafe fn test_body(&self) {
        // One loop.
        rt::object!(t = LoopFinderTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        rt::local!(w = While::construct(t, t.p0));
        t.return_(t.p0, t.start, w.exit);
        let mut chain: [Ptr<Node>; 1] = [w.loop_];
        t.check_nested_loops(chain.p().cast(), 1);
        let mut header: [Ptr<Node>; 1] = [w.loop_];
        let mut body: [Ptr<Node>; 2] = [w.branch, w.if_true];
        t.check_loop(header.p().cast(), 1, body.p().cast(), 2);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LaLoop1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    508,
                ))
                .0,
            ),
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                508,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                508,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaLoop1Test>(
                    TestFactoryImpl::<LoopAnalysisTestLaLoop1Test>::new_loop_analysis_test_la_loop1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoopAnalysisTestLaLoop1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_LOOP1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaLoop1TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaLoop1Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaLoop1Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaLoop1Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaLoop1Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaLoop1Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaLoop1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_LOOP1_TEST_VTABLE: rt::Const<(rt::VTable<LoopAnalysisTestLaLoop1TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LoopAnalysisTestLaLoop1TestVtable {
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
pub struct LoopAnalysisTestLaLoop1phiTest {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaLoop1phiTest, base: LoopAnalysisTest);

impl LoopAnalysisTestLaLoop1phiTest {
    pub unsafe fn test_body(&self) {
        // One loop with a simple phi.
        rt::object!(t = LoopFinderTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        rt::local!(w = While::construct(t, t.p0));
        let phi = t.graph.new_node_with_3_nodes(t.common.phi(MachineRepresentation::Tagged, 2), t.zero, t.one, w.loop_);
        t.return_(phi, t.start, w.exit);
        let mut chain: [Ptr<Node>; 1] = [w.loop_];
        t.check_nested_loops(chain.p().cast(), 1);
        let mut header: [Ptr<Node>; 2] = [w.loop_, phi];
        let mut body: [Ptr<Node>; 2] = [w.branch, w.if_true];
        t.check_loop(header.p().cast(), 2, body.p().cast(), 2);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_LOOP1PHI_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_loop1phi_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_LOOP1PHI_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LaLoop1phi".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    522,
                ))
                .0,
            ),
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                522,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                522,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaLoop1phiTest>(
                    TestFactoryImpl::<LoopAnalysisTestLaLoop1phiTest>::new_loop_analysis_test_la_loop1phi_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoopAnalysisTestLaLoop1phiTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_LOOP1PHI_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaLoop1phiTestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaLoop1phiTest),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaLoop1phiTest),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaLoop1phiTest),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaLoop1phiTest),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaLoop1phiTest),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaLoop1phiTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_LOOP1PHI_TEST_VTABLE: rt::Const<(rt::VTable<LoopAnalysisTestLaLoop1phiTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LoopAnalysisTestLaLoop1phiTestVtable {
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
pub struct LoopAnalysisTestLaLoop1cTest {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaLoop1cTest, base: LoopAnalysisTest);

impl LoopAnalysisTestLaLoop1cTest {
    pub unsafe fn test_body(&self) {
        // One loop with a counter.
        rt::object!(t = LoopFinderTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        rt::local!(w = While::construct(t, t.p0));
        let c = Counter::new(w, 0, 1);
        t.return_(c.phi, t.start, w.exit);
        let mut chain: [Ptr<Node>; 1] = [w.loop_];
        t.check_nested_loops(chain.p().cast(), 1);
        let mut header: [Ptr<Node>; 2] = [w.loop_, c.phi];
        let mut body: [Ptr<Node>; 3] = [w.branch, w.if_true, c.add];
        t.check_loop(header.p().cast(), 2, body.p().cast(), 3);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_LOOP1C_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_loop1c_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_LOOP1C_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LaLoop1c".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    538,
                ))
                .0,
            ),
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                538,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                538,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaLoop1cTest>(
                    TestFactoryImpl::<LoopAnalysisTestLaLoop1cTest>::new_loop_analysis_test_la_loop1c_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoopAnalysisTestLaLoop1cTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_LOOP1C_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaLoop1cTestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaLoop1cTest),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaLoop1cTest),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaLoop1cTest),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaLoop1cTest),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaLoop1cTest),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaLoop1cTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_LOOP1C_TEST_VTABLE: rt::Const<(rt::VTable<LoopAnalysisTestLaLoop1cTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LoopAnalysisTestLaLoop1cTestVtable {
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
pub struct LoopAnalysisTestLaLoop1eTest {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaLoop1eTest, base: LoopAnalysisTest);

impl LoopAnalysisTestLaLoop1eTest {
    pub unsafe fn test_body(&self) {
        // One loop with an effect phi.
        rt::object!(t = LoopFinderTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        rt::local!(w = While::construct(t, t.p0));
        let c = StoreLoop::new(w);
        t.return_(t.p0, c.phi, w.exit);
        let mut chain: [Ptr<Node>; 1] = [w.loop_];
        t.check_nested_loops(chain.p().cast(), 1);
        let mut header: [Ptr<Node>; 2] = [w.loop_, c.phi];
        let mut body: [Ptr<Node>; 3] = [w.branch, w.if_true, c.store];
        t.check_loop(header.p().cast(), 2, body.p().cast(), 3);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_LOOP1E_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_loop1e_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_LOOP1E_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LaLoop1e".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    553,
                ))
                .0,
            ),
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                553,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                553,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaLoop1eTest>(
                    TestFactoryImpl::<LoopAnalysisTestLaLoop1eTest>::new_loop_analysis_test_la_loop1e_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoopAnalysisTestLaLoop1eTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_LOOP1E_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaLoop1eTestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaLoop1eTest),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaLoop1eTest),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaLoop1eTest),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaLoop1eTest),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaLoop1eTest),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaLoop1eTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_LOOP1E_TEST_VTABLE: rt::Const<(rt::VTable<LoopAnalysisTestLaLoop1eTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LoopAnalysisTestLaLoop1eTestVtable {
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
pub struct LoopAnalysisTestLaLoop1dTest {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaLoop1dTest, base: LoopAnalysisTest);

impl LoopAnalysisTestLaLoop1dTest {
    pub unsafe fn test_body(&self) {
        // One loop with two counters.
        rt::object!(t = LoopFinderTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        rt::local!(w = While::construct(t, t.p0));
        let c1 = Counter::new(w, 0, 1);
        let c2 = Counter::new(w, 1, 1);
        t.return_(t.graph.new_node_with_2_nodes(INT_ADD.p(), c1.phi, c2.phi), t.start, w.exit);
        let mut chain: [Ptr<Node>; 1] = [w.loop_];
        t.check_nested_loops(chain.p().cast(), 1);
        let mut header: [Ptr<Node>; 3] = [w.loop_, c1.phi, c2.phi];
        let mut body: [Ptr<Node>; 4] = [w.branch, w.if_true, c1.add, c2.add];
        t.check_loop(header.p().cast(), 3, body.p().cast(), 4);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_LOOP1D_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_loop1d_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_LOOP1D_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LaLoop1d".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    568,
                ))
                .0,
            ),
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                568,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                568,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaLoop1dTest>(
                    TestFactoryImpl::<LoopAnalysisTestLaLoop1dTest>::new_loop_analysis_test_la_loop1d_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoopAnalysisTestLaLoop1dTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_LOOP1D_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaLoop1dTestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaLoop1dTest),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaLoop1dTest),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaLoop1dTest),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaLoop1dTest),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaLoop1dTest),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaLoop1dTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_LOOP1D_TEST_VTABLE: rt::Const<(rt::VTable<LoopAnalysisTestLaLoop1dTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LoopAnalysisTestLaLoop1dTestVtable {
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
pub struct LoopAnalysisTestLaLoop2Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaLoop2Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaLoop2Test {
    pub unsafe fn test_body(&self) {
        // One loop following another.
        rt::object!(t = LoopFinderTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        rt::local!(w1 = While::construct(t, t.p0));
        rt::local!(w2 = While::construct(t, t.p0));
        w2.chain(w1.exit);
        t.return_(t.p0, t.start, w2.exit);
        {
            let mut chain: [Ptr<Node>; 1] = [w1.loop_];
            t.check_nested_loops(chain.p().cast(), 1);
            let mut header: [Ptr<Node>; 1] = [w1.loop_];
            let mut body: [Ptr<Node>; 2] = [w1.branch, w1.if_true];
            t.check_loop(header.p().cast(), 1, body.p().cast(), 2);
        }
        let mut chain: [Ptr<Node>; 1] = [w2.loop_];
        t.check_nested_loops(chain.p().cast(), 1);
        let mut header: [Ptr<Node>; 1] = [w2.loop_];
        let mut body: [Ptr<Node>; 2] = [w2.branch, w2.if_true];
        t.check_loop(header.p().cast(), 1, body.p().cast(), 2);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_LOOP2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_loop2_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_LOOP2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LaLoop2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    584,
                ))
                .0,
            ),
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                584,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                584,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaLoop2Test>(
                    TestFactoryImpl::<LoopAnalysisTestLaLoop2Test>::new_loop_analysis_test_la_loop2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoopAnalysisTestLaLoop2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_LOOP2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaLoop2TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaLoop2Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaLoop2Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaLoop2Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaLoop2Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaLoop2Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaLoop2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_LOOP2_TEST_VTABLE: rt::Const<(rt::VTable<LoopAnalysisTestLaLoop2TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LoopAnalysisTestLaLoop2TestVtable {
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
pub struct LoopAnalysisTestLaLoop2cTest {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaLoop2cTest, base: LoopAnalysisTest);

impl LoopAnalysisTestLaLoop2cTest {
    pub unsafe fn test_body(&self) {
        // One loop following another, each with counters.
        rt::object!(t = LoopFinderTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        rt::local!(w1 = While::construct(t, t.p0));
        rt::local!(w2 = While::construct(t, t.p0));
        let c1 = Counter::new(w1, 0, 1);
        let c2 = Counter::new(w2, 0, 1);
        w2.chain(w1.exit);
        t.return_(t.graph.new_node_with_2_nodes(INT_ADD.p(), c1.phi, c2.phi), t.start, w2.exit);
        {
            let mut chain: [Ptr<Node>; 1] = [w1.loop_];
            t.check_nested_loops(chain.p().cast(), 1);
            let mut header: [Ptr<Node>; 2] = [w1.loop_, c1.phi];
            let mut body: [Ptr<Node>; 3] = [w1.branch, w1.if_true, c1.add];
            t.check_loop(header.p().cast(), 2, body.p().cast(), 3);
        }
        let mut chain: [Ptr<Node>; 1] = [w2.loop_];
        t.check_nested_loops(chain.p().cast(), 1);
        let mut header: [Ptr<Node>; 2] = [w2.loop_, c2.phi];
        let mut body: [Ptr<Node>; 3] = [w2.branch, w2.if_true, c2.add];
        t.check_loop(header.p().cast(), 2, body.p().cast(), 3);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_LOOP2C_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_loop2c_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_LOOP2C_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LaLoop2c".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    611,
                ))
                .0,
            ),
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                611,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                611,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaLoop2cTest>(
                    TestFactoryImpl::<LoopAnalysisTestLaLoop2cTest>::new_loop_analysis_test_la_loop2c_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoopAnalysisTestLaLoop2cTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_LOOP2C_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaLoop2cTestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaLoop2cTest),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaLoop2cTest),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaLoop2cTest),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaLoop2cTest),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaLoop2cTest),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaLoop2cTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_LOOP2C_TEST_VTABLE: rt::Const<(rt::VTable<LoopAnalysisTestLaLoop2cTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LoopAnalysisTestLaLoop2cTestVtable {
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
pub struct LoopAnalysisTestLaLoop2ccTest {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaLoop2ccTest, base: LoopAnalysisTest);

impl LoopAnalysisTestLaLoop2ccTest {
    pub unsafe fn test_body(&self) {
        // One loop following another; second loop uses phi from first.
        for i in 0..8i32 {
            rt::object!(t = LoopFinderTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
            rt::local!(w1 = While::construct(t, t.p0));
            rt::local!(w2 = While::construct(t, t.p0));
            let c1 = Counter::new(w1, 0, 1);
            // various usage scenarios for the second loop.
            let c2 = Counter::with_base(
                w2,
                if (i & 1) != 0 { t.p0 } else { c1.phi },
                if (i & 2) != 0 { t.p0 } else { c1.phi },
            );
            if (i & 3) != 0 {
                w2.branch.replace_input(0, c1.phi);
            }
            w2.chain(w1.exit);
            t.return_(t.graph.new_node_with_2_nodes(INT_ADD.p(), c1.phi, c2.phi), t.start, w2.exit);
            {
                let mut chain: [Ptr<Node>; 1] = [w1.loop_];
                t.check_nested_loops(chain.p().cast(), 1);
                let mut header: [Ptr<Node>; 2] = [w1.loop_, c1.phi];
                let mut body: [Ptr<Node>; 3] = [w1.branch, w1.if_true, c1.add];
                t.check_loop(header.p().cast(), 2, body.p().cast(), 3);
            }
            let mut chain: [Ptr<Node>; 1] = [w2.loop_];
            t.check_nested_loops(chain.p().cast(), 1);
            let mut header: [Ptr<Node>; 2] = [w2.loop_, c2.phi];
            let mut body: [Ptr<Node>; 3] = [w2.branch, w2.if_true, c2.add];
            t.check_loop(header.p().cast(), 2, body.p().cast(), 3);
        }
    }
}

pub static LOOP_ANALYSIS_TEST_LA_LOOP2CC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_loop2cc_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_LOOP2CC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LaLoop2cc".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    640,
                ))
                .0,
            ),
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                640,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                640,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaLoop2ccTest>(
                    TestFactoryImpl::<LoopAnalysisTestLaLoop2ccTest>::new_loop_analysis_test_la_loop2cc_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoopAnalysisTestLaLoop2ccTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_LOOP2CC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaLoop2ccTestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaLoop2ccTest),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaLoop2ccTest),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaLoop2ccTest),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaLoop2ccTest),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaLoop2ccTest),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaLoop2ccTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_LOOP2CC_TEST_VTABLE: rt::Const<(rt::VTable<LoopAnalysisTestLaLoop2ccTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LoopAnalysisTestLaLoop2ccTestVtable {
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
pub struct LoopAnalysisTestLaNestedLoop1Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaNestedLoop1Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaNestedLoop1Test {
    pub unsafe fn test_body(&self) {
        // One loop nested in another.
        rt::object!(t = LoopFinderTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        rt::local!(w1 = While::construct(t, t.p0));
        rt::local!(w2 = While::construct(t, t.p0));
        w2.nest(w1);
        t.return_(t.p0, t.start, w1.exit);
        let mut chain: [Ptr<Node>; 2] = [w1.loop_, w2.loop_];
        t.check_nested_loops(chain.p().cast(), 2);
        let mut h1: [Ptr<Node>; 1] = [w1.loop_];
        let mut b1: [Ptr<Node>; 6] = [w1.branch, w1.if_true, w2.loop_, w2.branch, w2.if_true, w2.exit];
        t.check_loop(h1.p().cast(), 1, b1.p().cast(), 6);
        let mut h2: [Ptr<Node>; 1] = [w2.loop_];
        let mut b2: [Ptr<Node>; 2] = [w2.branch, w2.if_true];
        t.check_loop(h2.p().cast(), 1, b2.p().cast(), 2);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_NESTED_LOOP1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_nested_loop1_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_NESTED_LOOP1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LaNestedLoop1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    675,
                ))
                .0,
            ),
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                675,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                675,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaNestedLoop1Test>(
                    TestFactoryImpl::<LoopAnalysisTestLaNestedLoop1Test>::new_loop_analysis_test_la_nested_loop1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoopAnalysisTestLaNestedLoop1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_NESTED_LOOP1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaNestedLoop1TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaNestedLoop1Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaNestedLoop1Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaNestedLoop1Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaNestedLoop1Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaNestedLoop1Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaNestedLoop1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_NESTED_LOOP1_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaNestedLoop1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaNestedLoop1TestVtable {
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
pub struct LoopAnalysisTestLaNestedLoop1cTest {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaNestedLoop1cTest, base: LoopAnalysisTest);

impl LoopAnalysisTestLaNestedLoop1cTest {
    pub unsafe fn test_body(&self) {
        // One loop nested in another, each with a counter.
        rt::object!(t = LoopFinderTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        rt::local!(w1 = While::construct(t, t.p0));
        rt::local!(w2 = While::construct(t, t.p0));
        let c1 = Counter::new(w1, 0, 1);
        let c2 = Counter::new(w2, 0, 1);
        w2.branch.replace_input(0, c2.phi);
        w2.nest(w1);
        t.return_(c1.phi, t.start, w1.exit);
        let mut chain: [Ptr<Node>; 2] = [w1.loop_, w2.loop_];
        t.check_nested_loops(chain.p().cast(), 2);
        let mut h1: [Ptr<Node>; 2] = [w1.loop_, c1.phi];
        let mut b1: [Ptr<Node>; 9] =
            [w1.branch, w1.if_true, w2.loop_, w2.branch, w2.if_true, w2.exit, c2.phi, c1.add, c2.add];
        t.check_loop(h1.p().cast(), 2, b1.p().cast(), 9);
        let mut h2: [Ptr<Node>; 2] = [w2.loop_, c2.phi];
        let mut b2: [Ptr<Node>; 3] = [w2.branch, w2.if_true, c2.add];
        t.check_loop(h2.p().cast(), 2, b2.p().cast(), 3);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_NESTED_LOOP1C_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_nested_loop1c_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_NESTED_LOOP1C_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LaNestedLoop1c".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    695,
                ))
                .0,
            ),
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                695,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                695,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaNestedLoop1cTest>(
                    TestFactoryImpl::<LoopAnalysisTestLaNestedLoop1cTest>::new_loop_analysis_test_la_nested_loop1c_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoopAnalysisTestLaNestedLoop1cTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_NESTED_LOOP1C_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaNestedLoop1cTestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaNestedLoop1cTest),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaNestedLoop1cTest),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaNestedLoop1cTest),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaNestedLoop1cTest),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaNestedLoop1cTest),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaNestedLoop1cTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_NESTED_LOOP1C_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaNestedLoop1cTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaNestedLoop1cTestVtable {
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
pub struct LoopAnalysisTestLaNestedLoop1xTest {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaNestedLoop1xTest, base: LoopAnalysisTest);

impl LoopAnalysisTestLaNestedLoop1xTest {
    pub unsafe fn test_body(&self) {
        // One loop nested in another.
        rt::object!(t = LoopFinderTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        rt::local!(w1 = While::construct(t, t.p0));
        rt::local!(w2 = While::construct(t, t.p0));
        w2.nest(w1);
        let op = t.common.phi(MachineRepresentation::Word32, 2);
        let p1a = t.graph.new_node_with_3_nodes(op, t.p0, t.p0, w1.loop_);
        let p1b = t.graph.new_node_with_3_nodes(op, t.p0, t.p0, w1.loop_);
        let p2a = t.graph.new_node_with_3_nodes(op, p1a, t.p0, w2.loop_);
        let p2b = t.graph.new_node_with_3_nodes(op, p1b, t.p0, w2.loop_);
        p1a.replace_input(1, p2b);
        p1b.replace_input(1, p2a);
        p2a.replace_input(1, p2b);
        p2b.replace_input(1, p2a);
        t.return_(t.p0, t.start, w1.exit);
        let mut chain: [Ptr<Node>; 2] = [w1.loop_, w2.loop_];
        t.check_nested_loops(chain.p().cast(), 2);
        let mut h1: [Ptr<Node>; 3] = [w1.loop_, p1a, p1b];
        let mut b1: [Ptr<Node>; 8] = [w1.branch, w1.if_true, w2.loop_, p2a, p2b, w2.branch, w2.if_true, w2.exit];
        t.check_loop(h1.p().cast(), 3, b1.p().cast(), 8);
        let mut h2: [Ptr<Node>; 3] = [w2.loop_, p2a, p2b];
        let mut b2: [Ptr<Node>; 2] = [w2.branch, w2.if_true];
        t.check_loop(h2.p().cast(), 3, b2.p().cast(), 2);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_NESTED_LOOP1X_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_nested_loop1x_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_NESTED_LOOP1X_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LaNestedLoop1x".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    719,
                ))
                .0,
            ),
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                719,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                719,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaNestedLoop1xTest>(
                    TestFactoryImpl::<LoopAnalysisTestLaNestedLoop1xTest>::new_loop_analysis_test_la_nested_loop1x_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoopAnalysisTestLaNestedLoop1xTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_NESTED_LOOP1X_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaNestedLoop1xTestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaNestedLoop1xTest),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaNestedLoop1xTest),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaNestedLoop1xTest),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaNestedLoop1xTest),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaNestedLoop1xTest),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaNestedLoop1xTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_NESTED_LOOP1X_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaNestedLoop1xTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaNestedLoop1xTestVtable {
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
pub struct LoopAnalysisTestLaNestedLoop2Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaNestedLoop2Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaNestedLoop2Test {
    pub unsafe fn test_body(&self) {
        // Two loops nested in an outer loop.
        rt::object!(t = LoopFinderTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        rt::local!(w1 = While::construct(t, t.p0));
        rt::local!(w2 = While::construct(t, t.p0));
        rt::local!(w3 = While::construct(t, t.p0));
        w2.nest(w1);
        w3.nest(w1);
        w3.chain(w2.exit);
        t.return_(t.p0, t.start, w1.exit);
        let mut chain1: [Ptr<Node>; 2] = [w1.loop_, w2.loop_];
        t.check_nested_loops(chain1.p().cast(), 2);
        let mut chain2: [Ptr<Node>; 2] = [w1.loop_, w3.loop_];
        t.check_nested_loops(chain2.p().cast(), 2);
        let mut h1: [Ptr<Node>; 1] = [w1.loop_];
        let mut b1: [Ptr<Node>; 10] =
            [w1.branch, w1.if_true, w2.loop_, w2.branch, w2.if_true, w2.exit, w3.loop_, w3.branch, w3.if_true, w3.exit];
        t.check_loop(h1.p().cast(), 1, b1.p().cast(), 10);
        let mut h2: [Ptr<Node>; 1] = [w2.loop_];
        let mut b2: [Ptr<Node>; 2] = [w2.branch, w2.if_true];
        t.check_loop(h2.p().cast(), 1, b2.p().cast(), 2);
        let mut h3: [Ptr<Node>; 1] = [w3.loop_];
        let mut b3: [Ptr<Node>; 2] = [w3.branch, w3.if_true];
        t.check_loop(h3.p().cast(), 1, b3.p().cast(), 2);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_NESTED_LOOP2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_nested_loop2_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_NESTED_LOOP2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LaNestedLoop2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    753,
                ))
                .0,
            ),
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                753,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                753,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaNestedLoop2Test>(
                    TestFactoryImpl::<LoopAnalysisTestLaNestedLoop2Test>::new_loop_analysis_test_la_nested_loop2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoopAnalysisTestLaNestedLoop2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_NESTED_LOOP2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaNestedLoop2TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaNestedLoop2Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaNestedLoop2Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaNestedLoop2Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaNestedLoop2Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaNestedLoop2Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaNestedLoop2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_NESTED_LOOP2_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaNestedLoop2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaNestedLoop2TestVtable {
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
pub struct LoopAnalysisTestLaNestedLoop3Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaNestedLoop3Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaNestedLoop3Test {
    pub unsafe fn test_body(&self) {
        // Three nested loops.
        rt::object!(t = LoopFinderTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        rt::local!(w1 = While::construct(t, t.p0));
        rt::local!(w2 = While::construct(t, t.p0));
        rt::local!(w3 = While::construct(t, t.p0));
        w2.loop_.replace_input(0, w1.if_true);
        w3.loop_.replace_input(0, w2.if_true);
        w2.loop_.replace_input(1, w3.exit);
        w1.loop_.replace_input(1, w2.exit);
        t.return_(t.p0, t.start, w1.exit);
        let mut chain: [Ptr<Node>; 3] = [w1.loop_, w2.loop_, w3.loop_];
        t.check_nested_loops(chain.p().cast(), 3);
        let mut h1: [Ptr<Node>; 1] = [w1.loop_];
        let mut b1: [Ptr<Node>; 10] =
            [w1.branch, w1.if_true, w2.loop_, w2.branch, w2.if_true, w2.exit, w3.loop_, w3.branch, w3.if_true, w3.exit];
        t.check_loop(h1.p().cast(), 1, b1.p().cast(), 10);
        let mut h2: [Ptr<Node>; 1] = [w2.loop_];
        let mut b2: [Ptr<Node>; 6] = [w2.branch, w2.if_true, w3.loop_, w3.branch, w3.if_true, w3.exit];
        t.check_loop(h2.p().cast(), 1, b2.p().cast(), 6);
        let mut h3: [Ptr<Node>; 1] = [w3.loop_];
        let mut b3: [Ptr<Node>; 2] = [w3.branch, w3.if_true];
        t.check_loop(h3.p().cast(), 1, b3.p().cast(), 2);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_NESTED_LOOP3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_nested_loop3_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_NESTED_LOOP3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LaNestedLoop3".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    784,
                ))
                .0,
            ),
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                784,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                784,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaNestedLoop3Test>(
                    TestFactoryImpl::<LoopAnalysisTestLaNestedLoop3Test>::new_loop_analysis_test_la_nested_loop3_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoopAnalysisTestLaNestedLoop3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_NESTED_LOOP3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaNestedLoop3TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaNestedLoop3Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaNestedLoop3Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaNestedLoop3Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaNestedLoop3Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaNestedLoop3Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaNestedLoop3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_NESTED_LOOP3_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaNestedLoop3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaNestedLoop3TestVtable {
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
pub struct LoopAnalysisTestLaNestedLoop3cTest {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaNestedLoop3cTest, base: LoopAnalysisTest);

impl LoopAnalysisTestLaNestedLoop3cTest {
    pub unsafe fn test_body(&self) {
        // Three nested loops with counters.
        rt::object!(t = LoopFinderTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        rt::local!(w1 = While::construct(t, t.p0));
        let c1 = Counter::new(w1, 0, 1);
        rt::local!(w2 = While::construct(t, t.p0));
        let c2 = Counter::new(w2, 0, 1);
        rt::local!(w3 = While::construct(t, t.p0));
        let c3 = Counter::new(w3, 0, 1);
        w2.loop_.replace_input(0, w1.if_true);
        w3.loop_.replace_input(0, w2.if_true);
        w2.loop_.replace_input(1, w3.exit);
        w1.loop_.replace_input(1, w2.exit);
        w1.branch.replace_input(0, c1.phi);
        w2.branch.replace_input(0, c2.phi);
        w3.branch.replace_input(0, c3.phi);
        t.return_(c1.phi, t.start, w1.exit);
        let mut chain: [Ptr<Node>; 3] = [w1.loop_, w2.loop_, w3.loop_];
        t.check_nested_loops(chain.p().cast(), 3);
        let mut h1: [Ptr<Node>; 2] = [w1.loop_, c1.phi];
        let mut b1: [Ptr<Node>; 15] = [
            w1.branch, w1.if_true, c1.add, c2.add, c2.add, c2.phi, c3.phi, w2.loop_, w2.branch, w2.if_true, w2.exit,
            w3.loop_, w3.branch, w3.if_true, w3.exit,
        ];
        t.check_loop(h1.p().cast(), 2, b1.p().cast(), 15);
        let mut h2: [Ptr<Node>; 2] = [w2.loop_, c2.phi];
        let mut b2: [Ptr<Node>; 9] =
            [w2.branch, w2.if_true, c2.add, c3.add, c3.phi, w3.loop_, w3.branch, w3.if_true, w3.exit];
        t.check_loop(h2.p().cast(), 2, b2.p().cast(), 9);
        let mut h3: [Ptr<Node>; 2] = [w3.loop_, c3.phi];
        let mut b3: [Ptr<Node>; 3] = [w3.branch, w3.if_true, c3.add];
        t.check_loop(h3.p().cast(), 2, b3.p().cast(), 3);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_NESTED_LOOP3C_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_nested_loop3c_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_NESTED_LOOP3C_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LaNestedLoop3c".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    813,
                ))
                .0,
            ),
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                813,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                813,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaNestedLoop3cTest>(
                    TestFactoryImpl::<LoopAnalysisTestLaNestedLoop3cTest>::new_loop_analysis_test_la_nested_loop3c_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoopAnalysisTestLaNestedLoop3cTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_NESTED_LOOP3C_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaNestedLoop3cTestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaNestedLoop3cTest),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaNestedLoop3cTest),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaNestedLoop3cTest),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaNestedLoop3cTest),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaNestedLoop3cTest),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaNestedLoop3cTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_NESTED_LOOP3C_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaNestedLoop3cTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaNestedLoop3cTestVtable {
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
pub struct LoopAnalysisTestLaMultipleExit1Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaMultipleExit1Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaMultipleExit1Test {
    pub unsafe fn test_body(&self) {
        let max_exits: i32 = 10;
        rt::local!(merge, [Ptr<Node>; 11]);
        rt::local!(body, [Ptr<Node>; 20]);
        // A single loop with {i} exits.
        for i in 1..max_exits {
            rt::object!(t = LoopFinderTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let cond = t.p0;
            let mut merge_count: i32 = 0;
            let mut body_count: i32 = 0;
            let loop_ =
                t.graph.new_node_with_2_nodes(t.common.loop_(2, Ptr::to(&mut FeedbackSource::new())), t.start, t.start);
            let mut last = loop_;
            for _ in 0..i {
                let branch = t.graph.new_node_with_2_nodes(
                    t.common.branch(BranchHint::None, BranchSemantics::Unspecified),
                    cond,
                    last,
                );
                let if_true = t.graph.new_node_with_node(t.common.if_true(), branch);
                let exit = t.graph.new_node_with_node(t.common.if_false(), branch);
                last = if_true;
                let v = body_count;
                body_count = v.wrapping_add(1);
                *body.cast::<Ptr<Node>>().offset(v as isize).m() = branch;
                let v_2 = body_count;
                body_count = v_2.wrapping_add(1);
                *body.cast::<Ptr<Node>>().offset(v_2 as isize).m() = if_true;
                let v_3 = merge_count;
                merge_count = v_3.wrapping_add(1);
                *merge.cast::<Ptr<Node>>().offset(v_3 as isize).m() = exit;
            }
            loop_.replace_input(1, last); // form loop backedge.
            let end = t.graph.new_node_with_input_count(t.common.merge(i), i, merge.cast(), false); // form exit.
            t.graph.set_end(end);
            let mut h: [Ptr<Node>; 1] = [loop_];
            t.check_loop(h.p().cast(), 1, body.cast(), body_count);
        }
    }
}

pub static LOOP_ANALYSIS_TEST_LA_MULTIPLE_EXIT1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_multiple_exit1_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MULTIPLE_EXIT1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaMultipleExit1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 850)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 850), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 850), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaMultipleExit1Test>(TestFactoryImpl::<LoopAnalysisTestLaMultipleExit1Test>::new_loop_analysis_test_la_multiple_exit1_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaMultipleExit1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_MULTIPLE_EXIT1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaMultipleExit1TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaMultipleExit1Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaMultipleExit1Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaMultipleExit1Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaMultipleExit1Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaMultipleExit1Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaMultipleExit1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_MULTIPLE_EXIT1_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaMultipleExit1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaMultipleExit1TestVtable {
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
pub struct LoopAnalysisTestLaMultipleBackedge1Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaMultipleBackedge1Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaMultipleBackedge1Test {
    pub unsafe fn test_body(&self) {
        let max_backedges: i32 = 10;
        rt::local!(loop_inputs, [Ptr<Node>; 11]);
        rt::local!(body, [Ptr<Node>; 30]);
        // A single loop with {i} backedges.
        for i in 1..max_backedges {
            rt::object!(t = LoopFinderTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let mut j: i32 = 0;
            while j <= i {
                *loop_inputs.cast::<Ptr<Node>>().offset(j as isize).m() = t.start;
                j += 1;
            }
            let loop_ = t.graph.new_node_with_input_count(
                t.common.loop_(1 + i, Ptr::to(&mut FeedbackSource::new())),
                1 + i,
                loop_inputs.cast(),
                false,
            );
            let cond = t.p0;
            let mut body_count: i32 = 0;
            let mut exit = loop_;
            for b in 0..i {
                let branch = t.graph.new_node_with_2_nodes(
                    t.common.branch(BranchHint::None, BranchSemantics::Unspecified),
                    cond,
                    exit,
                );
                let if_true = t.graph.new_node_with_node(t.common.if_true(), branch);
                let if_false = t.graph.new_node_with_node(t.common.if_false(), branch);
                exit = if_false;
                let v = body_count;
                body_count = v.wrapping_add(1);
                *body.cast::<Ptr<Node>>().offset(v as isize).m() = branch;
                let v_2 = body_count;
                body_count = v_2.wrapping_add(1);
                *body.cast::<Ptr<Node>>().offset(v_2 as isize).m() = if_true;
                if b != i - 1 {
                    let v_3 = body_count;
                    body_count = v_3.wrapping_add(1);
                    *body.cast::<Ptr<Node>>().offset(v_3 as isize).m() = if_false;
                }
                loop_.replace_input(1 + b, if_true);
            }
            t.graph.set_end(exit);
            let mut h: [Ptr<Node>; 1] = [loop_];
            t.check_loop(h.p().cast(), 1, body.cast(), body_count);
        }
    }
}

pub static LOOP_ANALYSIS_TEST_LA_MULTIPLE_BACKEDGE1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_multiple_backedge1_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MULTIPLE_BACKEDGE1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaMultipleBackedge1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 885)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 885), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 885), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaMultipleBackedge1Test>(TestFactoryImpl::<LoopAnalysisTestLaMultipleBackedge1Test>::new_loop_analysis_test_la_multiple_backedge1_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaMultipleBackedge1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_MULTIPLE_BACKEDGE1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaMultipleBackedge1TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaMultipleBackedge1Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaMultipleBackedge1Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaMultipleBackedge1Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaMultipleBackedge1Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaMultipleBackedge1Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaMultipleBackedge1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_MULTIPLE_BACKEDGE1_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaMultipleBackedge1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaMultipleBackedge1TestVtable {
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
pub struct LoopAnalysisTestLaEdgeMatrix1Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaEdgeMatrix1Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaEdgeMatrix1Test {
    pub unsafe fn test_body(&self) {
        // Test various kinds of extra edges added to a simple loop.
        for i in 0..3i32 {
            for j in 0..3i32 {
                for k in 0..3i32 {
                    rt::object!(t = LoopFinderTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
                    let p1 = t.jsgraph.int32_constant(11);
                    let p2 = t.jsgraph.int32_constant(22);
                    let p3 = t.jsgraph.int32_constant(33);
                    let loop_ = t.graph.new_node_with_2_nodes(
                        t.common.loop_(2, Ptr::to(&mut FeedbackSource::new())),
                        t.start,
                        t.start,
                    );
                    let phi =
                        t.graph.new_node_with_3_nodes(t.common.phi(MachineRepresentation::Word32, 2), t.one, p1, loop_);
                    let cond = t.graph.new_node_with_2_nodes(INT_ADD.p(), phi, p2);
                    let branch = t.graph.new_node_with_2_nodes(
                        t.common.branch(BranchHint::None, BranchSemantics::Unspecified),
                        cond,
                        loop_,
                    );
                    let if_true = t.graph.new_node_with_node(t.common.if_true(), branch);
                    let exit = t.graph.new_node_with_node(t.common.if_false(), branch);
                    loop_.replace_input(1, if_true);
                    let zero = t.graph.new_node_2(t.common.int32_constant(0));
                    let ret_ = t.graph.new_node_with_4_nodes(t.common.return_(1), zero, p3, t.start, exit);
                    t.graph.set_end(ret_);
                    let mut choices: [Ptr<Node>; 3] = [p1, phi, cond];
                    p1.replace_uses(*choices.p().cast::<Ptr<Node>>().offset(i as isize));
                    p2.replace_uses(*choices.p().cast::<Ptr<Node>>().offset(j as isize));
                    p3.replace_uses(*choices.p().cast::<Ptr<Node>>().offset(k as isize));
                    let mut header: [Ptr<Node>; 2] = [loop_, phi];
                    let mut body: [Ptr<Node>; 3] = [cond, branch, if_true];
                    t.check_loop(header.p().cast(), 2, body.p().cast(), 3);
                }
            }
        }
    }
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_edge_matrix1_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LaEdgeMatrix1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    921,
                ))
                .0,
            ),
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                921,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                921,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaEdgeMatrix1Test>(
                    TestFactoryImpl::<LoopAnalysisTestLaEdgeMatrix1Test>::new_loop_analysis_test_la_edge_matrix1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoopAnalysisTestLaEdgeMatrix1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaEdgeMatrix1TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix1Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix1Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix1Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix1Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix1Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX1_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaEdgeMatrix1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaEdgeMatrix1TestVtable {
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
pub struct LoopAnalysisTestLaEdgeMatrix2_0Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaEdgeMatrix2_0Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaEdgeMatrix2_0Test {
    pub unsafe fn test_body(&self) { self.run_edge_matrix2(0); }
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_0_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_edge_matrix2_0_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaEdgeMatrix2_0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 957)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 957), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 957), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaEdgeMatrix2_0Test>(TestFactoryImpl::<LoopAnalysisTestLaEdgeMatrix2_0Test>::new_loop_analysis_test_la_edge_matrix2_0_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaEdgeMatrix2_0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaEdgeMatrix2_0TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_0Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_0Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_0Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_0Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_0Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_0Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_0_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaEdgeMatrix2_0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaEdgeMatrix2_0TestVtable {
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
pub struct LoopAnalysisTestLaEdgeMatrix2_1Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaEdgeMatrix2_1Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaEdgeMatrix2_1Test {
    pub unsafe fn test_body(&self) { self.run_edge_matrix2(1); }
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_edge_matrix2_1_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaEdgeMatrix2_1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 959)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 959), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 959), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaEdgeMatrix2_1Test>(TestFactoryImpl::<LoopAnalysisTestLaEdgeMatrix2_1Test>::new_loop_analysis_test_la_edge_matrix2_1_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaEdgeMatrix2_1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaEdgeMatrix2_1TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_1Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_1Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_1Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_1Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_1Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_1_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaEdgeMatrix2_1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaEdgeMatrix2_1TestVtable {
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
pub struct LoopAnalysisTestLaEdgeMatrix2_2Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaEdgeMatrix2_2Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaEdgeMatrix2_2Test {
    pub unsafe fn test_body(&self) { self.run_edge_matrix2(2); }
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_edge_matrix2_2_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaEdgeMatrix2_2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 961)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 961), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 961), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaEdgeMatrix2_2Test>(TestFactoryImpl::<LoopAnalysisTestLaEdgeMatrix2_2Test>::new_loop_analysis_test_la_edge_matrix2_2_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaEdgeMatrix2_2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaEdgeMatrix2_2TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_2Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_2Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_2Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_2Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_2Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_2_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaEdgeMatrix2_2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaEdgeMatrix2_2TestVtable {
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
pub struct LoopAnalysisTestLaEdgeMatrix2_3Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaEdgeMatrix2_3Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaEdgeMatrix2_3Test {
    pub unsafe fn test_body(&self) { self.run_edge_matrix2(3); }
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_edge_matrix2_3_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaEdgeMatrix2_3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 963)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 963), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 963), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaEdgeMatrix2_3Test>(TestFactoryImpl::<LoopAnalysisTestLaEdgeMatrix2_3Test>::new_loop_analysis_test_la_edge_matrix2_3_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaEdgeMatrix2_3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaEdgeMatrix2_3TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_3Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_3Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_3Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_3Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_3Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_3_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaEdgeMatrix2_3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaEdgeMatrix2_3TestVtable {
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
pub struct LoopAnalysisTestLaEdgeMatrix2_4Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaEdgeMatrix2_4Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaEdgeMatrix2_4Test {
    pub unsafe fn test_body(&self) { self.run_edge_matrix2(4); }
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_4_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_edge_matrix2_4_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_4_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaEdgeMatrix2_4".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 965)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 965), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 965), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaEdgeMatrix2_4Test>(TestFactoryImpl::<LoopAnalysisTestLaEdgeMatrix2_4Test>::new_loop_analysis_test_la_edge_matrix2_4_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaEdgeMatrix2_4Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_4_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaEdgeMatrix2_4TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_4Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_4Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_4Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_4Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_4Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix2_4Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_4_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaEdgeMatrix2_4TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaEdgeMatrix2_4TestVtable {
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

/// Test all possible legal triply-nested loops with conditions and phis.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaEdgeMatrix3_0Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaEdgeMatrix3_0Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaEdgeMatrix3_0Test {
    pub unsafe fn test_body(&self) { self.run_edge_matrix3_i(0); }
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_0_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_edge_matrix3_0_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaEdgeMatrix3_0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 968)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 968), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 968), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaEdgeMatrix3_0Test>(TestFactoryImpl::<LoopAnalysisTestLaEdgeMatrix3_0Test>::new_loop_analysis_test_la_edge_matrix3_0_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaEdgeMatrix3_0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_0_TEST_VTABLE));
        // Test all possible legal triply-nested loops with conditions and phis.
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaEdgeMatrix3_0TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_0Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_0Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_0Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_0Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_0Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_0Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_0_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaEdgeMatrix3_0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaEdgeMatrix3_0TestVtable {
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
pub struct LoopAnalysisTestLaEdgeMatrix3_1Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaEdgeMatrix3_1Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaEdgeMatrix3_1Test {
    pub unsafe fn test_body(&self) { self.run_edge_matrix3_i(1); }
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_edge_matrix3_1_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaEdgeMatrix3_1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 970)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 970), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 970), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaEdgeMatrix3_1Test>(TestFactoryImpl::<LoopAnalysisTestLaEdgeMatrix3_1Test>::new_loop_analysis_test_la_edge_matrix3_1_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaEdgeMatrix3_1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaEdgeMatrix3_1TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_1Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_1Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_1Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_1Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_1Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_1_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaEdgeMatrix3_1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaEdgeMatrix3_1TestVtable {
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
pub struct LoopAnalysisTestLaEdgeMatrix3_2Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaEdgeMatrix3_2Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaEdgeMatrix3_2Test {
    pub unsafe fn test_body(&self) { self.run_edge_matrix3_i(2); }
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_edge_matrix3_2_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaEdgeMatrix3_2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 972)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 972), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 972), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaEdgeMatrix3_2Test>(TestFactoryImpl::<LoopAnalysisTestLaEdgeMatrix3_2Test>::new_loop_analysis_test_la_edge_matrix3_2_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaEdgeMatrix3_2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaEdgeMatrix3_2TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_2Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_2Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_2Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_2Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_2Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_2_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaEdgeMatrix3_2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaEdgeMatrix3_2TestVtable {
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
pub struct LoopAnalysisTestLaEdgeMatrix3_3Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaEdgeMatrix3_3Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaEdgeMatrix3_3Test {
    pub unsafe fn test_body(&self) { self.run_edge_matrix3_i(3); }
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_edge_matrix3_3_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaEdgeMatrix3_3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 974)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 974), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 974), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaEdgeMatrix3_3Test>(TestFactoryImpl::<LoopAnalysisTestLaEdgeMatrix3_3Test>::new_loop_analysis_test_la_edge_matrix3_3_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaEdgeMatrix3_3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaEdgeMatrix3_3TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_3Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_3Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_3Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_3Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_3Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_3_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaEdgeMatrix3_3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaEdgeMatrix3_3TestVtable {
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
pub struct LoopAnalysisTestLaEdgeMatrix3_4Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaEdgeMatrix3_4Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaEdgeMatrix3_4Test {
    pub unsafe fn test_body(&self) { self.run_edge_matrix3_i(4); }
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_4_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_edge_matrix3_4_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_4_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaEdgeMatrix3_4".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 976)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 976), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 976), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaEdgeMatrix3_4Test>(TestFactoryImpl::<LoopAnalysisTestLaEdgeMatrix3_4Test>::new_loop_analysis_test_la_edge_matrix3_4_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaEdgeMatrix3_4Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_4_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaEdgeMatrix3_4TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_4Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_4Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_4Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_4Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_4Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_4Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_4_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaEdgeMatrix3_4TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaEdgeMatrix3_4TestVtable {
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
pub struct LoopAnalysisTestLaEdgeMatrix3_5Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaEdgeMatrix3_5Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaEdgeMatrix3_5Test {
    pub unsafe fn test_body(&self) { self.run_edge_matrix3_i(5); }
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_5_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_edge_matrix3_5_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_5_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaEdgeMatrix3_5".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 978)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 978), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 978), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaEdgeMatrix3_5Test>(TestFactoryImpl::<LoopAnalysisTestLaEdgeMatrix3_5Test>::new_loop_analysis_test_la_edge_matrix3_5_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaEdgeMatrix3_5Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_5_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaEdgeMatrix3_5TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_5Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_5Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_5Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_5Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_5Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaEdgeMatrix3_5Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_5_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaEdgeMatrix3_5TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaEdgeMatrix3_5TestVtable {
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
pub struct LoopAnalysisTestLaManyChained30Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaManyChained30Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaManyChained30Test {
    pub unsafe fn test_body(&self) { self.run_many_chained_loops_i(30); }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_30_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_chained_30_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_30_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaManyChained_30".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 980)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 980), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 980), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaManyChained30Test>(TestFactoryImpl::<LoopAnalysisTestLaManyChained30Test>::new_loop_analysis_test_la_many_chained_30_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaManyChained30Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_MANY_CHAINED30_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyChained30TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaManyChained30Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaManyChained30Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaManyChained30Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaManyChained30Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaManyChained30Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaManyChained30Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_CHAINED30_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaManyChained30TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaManyChained30TestVtable {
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
pub struct LoopAnalysisTestLaManyChained31Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaManyChained31Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaManyChained31Test {
    pub unsafe fn test_body(&self) { self.run_many_chained_loops_i(31); }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_31_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_chained_31_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_31_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaManyChained_31".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 981)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 981), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 981), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaManyChained31Test>(TestFactoryImpl::<LoopAnalysisTestLaManyChained31Test>::new_loop_analysis_test_la_many_chained_31_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaManyChained31Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_MANY_CHAINED31_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyChained31TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaManyChained31Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaManyChained31Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaManyChained31Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaManyChained31Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaManyChained31Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaManyChained31Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_CHAINED31_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaManyChained31TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaManyChained31TestVtable {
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
pub struct LoopAnalysisTestLaManyChained32Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaManyChained32Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaManyChained32Test {
    pub unsafe fn test_body(&self) { self.run_many_chained_loops_i(32); }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_chained_32_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaManyChained_32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 982)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 982), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 982), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaManyChained32Test>(TestFactoryImpl::<LoopAnalysisTestLaManyChained32Test>::new_loop_analysis_test_la_many_chained_32_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaManyChained32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_MANY_CHAINED32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyChained32TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaManyChained32Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaManyChained32Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaManyChained32Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaManyChained32Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaManyChained32Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaManyChained32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_CHAINED32_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaManyChained32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaManyChained32TestVtable {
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
pub struct LoopAnalysisTestLaManyChained33Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaManyChained33Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaManyChained33Test {
    pub unsafe fn test_body(&self) { self.run_many_chained_loops_i(33); }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_33_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_chained_33_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_33_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaManyChained_33".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 983)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 983), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 983), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaManyChained33Test>(TestFactoryImpl::<LoopAnalysisTestLaManyChained33Test>::new_loop_analysis_test_la_many_chained_33_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaManyChained33Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_MANY_CHAINED33_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyChained33TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaManyChained33Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaManyChained33Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaManyChained33Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaManyChained33Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaManyChained33Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaManyChained33Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_CHAINED33_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaManyChained33TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaManyChained33TestVtable {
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
pub struct LoopAnalysisTestLaManyChained34Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaManyChained34Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaManyChained34Test {
    pub unsafe fn test_body(&self) { self.run_many_chained_loops_i(34); }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_34_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_chained_34_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_34_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaManyChained_34".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 984)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 984), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 984), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaManyChained34Test>(TestFactoryImpl::<LoopAnalysisTestLaManyChained34Test>::new_loop_analysis_test_la_many_chained_34_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaManyChained34Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_MANY_CHAINED34_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyChained34TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaManyChained34Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaManyChained34Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaManyChained34Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaManyChained34Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaManyChained34Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaManyChained34Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_CHAINED34_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaManyChained34TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaManyChained34TestVtable {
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
pub struct LoopAnalysisTestLaManyChained62Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaManyChained62Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaManyChained62Test {
    pub unsafe fn test_body(&self) { self.run_many_chained_loops_i(62); }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_62_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_chained_62_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_62_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaManyChained_62".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 985)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 985), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 985), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaManyChained62Test>(TestFactoryImpl::<LoopAnalysisTestLaManyChained62Test>::new_loop_analysis_test_la_many_chained_62_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaManyChained62Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_MANY_CHAINED62_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyChained62TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaManyChained62Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaManyChained62Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaManyChained62Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaManyChained62Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaManyChained62Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaManyChained62Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_CHAINED62_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaManyChained62TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaManyChained62TestVtable {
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
pub struct LoopAnalysisTestLaManyChained63Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaManyChained63Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaManyChained63Test {
    pub unsafe fn test_body(&self) { self.run_many_chained_loops_i(63); }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_63_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_chained_63_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_63_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaManyChained_63".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 986)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 986), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 986), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaManyChained63Test>(TestFactoryImpl::<LoopAnalysisTestLaManyChained63Test>::new_loop_analysis_test_la_many_chained_63_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaManyChained63Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_MANY_CHAINED63_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyChained63TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaManyChained63Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaManyChained63Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaManyChained63Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaManyChained63Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaManyChained63Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaManyChained63Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_CHAINED63_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaManyChained63TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaManyChained63TestVtable {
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
pub struct LoopAnalysisTestLaManyChained64Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaManyChained64Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaManyChained64Test {
    pub unsafe fn test_body(&self) { self.run_many_chained_loops_i(64); }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_chained_64_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaManyChained_64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 987)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 987), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 987), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaManyChained64Test>(TestFactoryImpl::<LoopAnalysisTestLaManyChained64Test>::new_loop_analysis_test_la_many_chained_64_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaManyChained64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_MANY_CHAINED64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyChained64TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaManyChained64Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaManyChained64Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaManyChained64Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaManyChained64Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaManyChained64Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaManyChained64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_CHAINED64_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaManyChained64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaManyChained64TestVtable {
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
pub struct LoopAnalysisTestLaManyNested30Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaManyNested30Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaManyNested30Test {
    pub unsafe fn test_body(&self) { self.run_many_nested_loops_i(30); }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_NESTED_30_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_nested_30_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_NESTED_30_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaManyNested_30".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 989)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 989), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 989), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaManyNested30Test>(TestFactoryImpl::<LoopAnalysisTestLaManyNested30Test>::new_loop_analysis_test_la_many_nested_30_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaManyNested30Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_MANY_NESTED30_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyNested30TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaManyNested30Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaManyNested30Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaManyNested30Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaManyNested30Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaManyNested30Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaManyNested30Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_NESTED30_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaManyNested30TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaManyNested30TestVtable {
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
pub struct LoopAnalysisTestLaManyNested31Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaManyNested31Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaManyNested31Test {
    pub unsafe fn test_body(&self) { self.run_many_nested_loops_i(31); }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_NESTED_31_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_nested_31_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_NESTED_31_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaManyNested_31".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 990)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 990), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 990), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaManyNested31Test>(TestFactoryImpl::<LoopAnalysisTestLaManyNested31Test>::new_loop_analysis_test_la_many_nested_31_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaManyNested31Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_MANY_NESTED31_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyNested31TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaManyNested31Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaManyNested31Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaManyNested31Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaManyNested31Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaManyNested31Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaManyNested31Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_NESTED31_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaManyNested31TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaManyNested31TestVtable {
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
pub struct LoopAnalysisTestLaManyNested32Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaManyNested32Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaManyNested32Test {
    pub unsafe fn test_body(&self) { self.run_many_nested_loops_i(32); }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_NESTED_32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_nested_32_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_NESTED_32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaManyNested_32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 991)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 991), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 991), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaManyNested32Test>(TestFactoryImpl::<LoopAnalysisTestLaManyNested32Test>::new_loop_analysis_test_la_many_nested_32_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaManyNested32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_MANY_NESTED32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyNested32TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaManyNested32Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaManyNested32Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaManyNested32Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaManyNested32Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaManyNested32Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaManyNested32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_NESTED32_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaManyNested32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaManyNested32TestVtable {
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
pub struct LoopAnalysisTestLaManyNested33Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaManyNested33Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaManyNested33Test {
    pub unsafe fn test_body(&self) { self.run_many_nested_loops_i(33); }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_NESTED_33_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_nested_33_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_NESTED_33_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaManyNested_33".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 992)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 992), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 992), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaManyNested33Test>(TestFactoryImpl::<LoopAnalysisTestLaManyNested33Test>::new_loop_analysis_test_la_many_nested_33_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaManyNested33Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_MANY_NESTED33_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyNested33TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaManyNested33Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaManyNested33Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaManyNested33Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaManyNested33Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaManyNested33Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaManyNested33Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_NESTED33_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaManyNested33TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaManyNested33TestVtable {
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
pub struct LoopAnalysisTestLaManyNested34Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaManyNested34Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaManyNested34Test {
    pub unsafe fn test_body(&self) { self.run_many_nested_loops_i(34); }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_NESTED_34_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_nested_34_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_NESTED_34_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaManyNested_34".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 993)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 993), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 993), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaManyNested34Test>(TestFactoryImpl::<LoopAnalysisTestLaManyNested34Test>::new_loop_analysis_test_la_many_nested_34_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaManyNested34Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_MANY_NESTED34_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyNested34TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaManyNested34Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaManyNested34Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaManyNested34Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaManyNested34Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaManyNested34Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaManyNested34Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_NESTED34_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaManyNested34TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaManyNested34TestVtable {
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
pub struct LoopAnalysisTestLaManyNested62Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaManyNested62Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaManyNested62Test {
    pub unsafe fn test_body(&self) { self.run_many_nested_loops_i(62); }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_NESTED_62_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_nested_62_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_NESTED_62_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaManyNested_62".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 994)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 994), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 994), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaManyNested62Test>(TestFactoryImpl::<LoopAnalysisTestLaManyNested62Test>::new_loop_analysis_test_la_many_nested_62_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaManyNested62Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_MANY_NESTED62_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyNested62TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaManyNested62Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaManyNested62Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaManyNested62Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaManyNested62Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaManyNested62Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaManyNested62Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_NESTED62_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaManyNested62TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaManyNested62TestVtable {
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
pub struct LoopAnalysisTestLaManyNested63Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaManyNested63Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaManyNested63Test {
    pub unsafe fn test_body(&self) { self.run_many_nested_loops_i(63); }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_NESTED_63_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_nested_63_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_NESTED_63_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaManyNested_63".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 995)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 995), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 995), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaManyNested63Test>(TestFactoryImpl::<LoopAnalysisTestLaManyNested63Test>::new_loop_analysis_test_la_many_nested_63_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaManyNested63Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_MANY_NESTED63_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyNested63TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaManyNested63Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaManyNested63Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaManyNested63Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaManyNested63Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaManyNested63Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaManyNested63Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_NESTED63_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaManyNested63TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaManyNested63TestVtable {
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
pub struct LoopAnalysisTestLaManyNested64Test {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaManyNested64Test, base: LoopAnalysisTest);

impl LoopAnalysisTestLaManyNested64Test {
    pub unsafe fn test_body(&self) { self.run_many_nested_loops_i(64); }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_NESTED_64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_nested_64_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_NESTED_64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0), c"LaManyNested_64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 996)).0), get_type_id_loop_analysis_test(), SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 996), SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(), 996), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaManyNested64Test>(TestFactoryImpl::<LoopAnalysisTestLaManyNested64Test>::new_loop_analysis_test_la_many_nested_64_test())).0).release().cast())
    };
}

impl LoopAnalysisTestLaManyNested64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_MANY_NESTED64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyNested64TestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaManyNested64Test),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaManyNested64Test),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaManyNested64Test),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaManyNested64Test),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaManyNested64Test),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaManyNested64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_NESTED64_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaManyNested64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaManyNested64TestVtable {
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
pub struct LoopAnalysisTestLaPhiTangleTest {
    pub base: LoopAnalysisTest,
}

rt::derives!(LoopAnalysisTestLaPhiTangleTest, base: LoopAnalysisTest);

impl LoopAnalysisTestLaPhiTangleTest {
    pub unsafe fn test_body(&self) {
        rt::object!(t = LoopFinderTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
    }
}

pub static LOOP_ANALYSIS_TEST_LA_PHI_TANGLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_phi_tangle_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_PHI_TANGLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoopAnalysisTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LaPhiTangle".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    998,
                ))
                .0,
            ),
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                998,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".p(),
                998,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoopAnalysisTestLaPhiTangleTest>(
                    TestFactoryImpl::<LoopAnalysisTestLaPhiTangleTest>::new_loop_analysis_test_la_phi_tangle_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoopAnalysisTestLaPhiTangleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopAnalysisTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_ANALYSIS_TEST_LA_PHI_TANGLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopAnalysisTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaPhiTangleTestVtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTestLaPhiTangleTest),
    pub delete: unsafe fn(*mut LoopAnalysisTestLaPhiTangleTest),
    pub set_up: unsafe fn(*mut LoopAnalysisTestLaPhiTangleTest),
    pub tear_down: unsafe fn(*mut LoopAnalysisTestLaPhiTangleTest),
    pub test_body: unsafe fn(*mut LoopAnalysisTestLaPhiTangleTest),
    pub setup: unsafe fn(*mut LoopAnalysisTestLaPhiTangleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_ANALYSIS_TEST_LA_PHI_TANGLE_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTestLaPhiTangleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopAnalysisTestLaPhiTangleTestVtable {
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
