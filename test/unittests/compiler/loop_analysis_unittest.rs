// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/loop-analysis-unittest.cc

use crate::lib::algorithm::find_ptr;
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
use crate::lib::ostream::shl_4;
use crate::lib::string::basic_string;
use crate::src::base::flags::Flags;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::{check, check_2, check_eq, cmp_eq_impl_ptr_2, cmp_ne_impl_ptr, v8_fatal};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::loop_analysis::{LoopFinder, LoopTree, LoopTreeLoop};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_graph_visualizer::AsRPO;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_loop_analysis_test;
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
    WithZoneMixinTestWithIsolate,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub static INT_ADD: rt::Global<Operator> = rt::Global::zeroed();

pub unsafe fn start_int_add() {
    Operator::construct(
        INT_ADD.p(),
        IrOpcodeValue::Int32Add as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Pure),
        c"Int32Add".as_ptr(),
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
    Operator::construct(
        INT_LT.p(),
        IrOpcodeValue::Int32LessThan as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Pure),
        c"Int32LessThan".as_ptr(),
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
    Operator::construct(
        STORE.p(),
        IrOpcodeValue::Store as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"Store".as_ptr(),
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
    pub isolate: *mut Isolate,
    pub zone: *mut Zone,
    pub tick_counter: TickCounter,
    pub common: CommonOperatorBuilder,
    pub graph: TFGraph,
    pub jsgraph: JSGraph,
    pub start: *mut Node,
    pub end: *mut Node,
    pub p0: *mut Node,
    pub zero: *mut Node,
    pub one: *mut Node,
    pub half: *mut Node,
    pub self_: *mut Node,
    pub dead: *mut Node,
    pub leaf: [*mut Node; NUM_LEAFS as usize],
    pub loop_tree: *mut LoopTree,
}

impl LoopFinderTester {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSGraph::destroy(&raw mut (*this).jsgraph); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).tick_counter = TickCounter::new();
        CommonOperatorBuilder::construct(&raw mut (*this).common, zone);
        TFGraph::construct(&raw mut (*this).graph, zone);
        JSGraph::construct(
            &raw mut (*this).jsgraph,
            isolate,
            &raw mut (*this).graph,
            &raw mut (*this).common,
            std::ptr::null_mut::<JSOperatorBuilder>(),
            std::ptr::null_mut::<SimplifiedOperatorBuilder>(),
            std::ptr::null_mut::<MachineOperatorBuilder>(),
        );
        (*this).start =
            TFGraph::new_node_2(&raw mut (*this).graph, CommonOperatorBuilder::start(&raw mut (*this).common, 1));
        (*this).end = TFGraph::new_node_operator_node(
            &raw mut (*this).graph,
            CommonOperatorBuilder::end(&raw mut (*this).common, 1),
            (*this).start,
        );
        (*this).p0 = TFGraph::new_node_operator_node(
            &raw mut (*this).graph,
            CommonOperatorBuilder::parameter(&raw mut (*this).common, 0, std::ptr::null::<i8>()),
            (*this).start,
        );
        (*this).zero = MachineGraph::int32_constant(&raw mut (*this).jsgraph.base, 0);
        (*this).one = JSGraph::one_constant(&raw mut (*this).jsgraph).to_node_ptr();
        (*this).half = JSGraph::constant_no_hole(&raw mut (*this).jsgraph, 0.5);
        (*this).self_ = TFGraph::new_node_2(
            &raw mut (*this).graph,
            CommonOperatorBuilder::int32_constant(&raw mut (*this).common, -1430532899),
        );
        (*this).dead =
            TFGraph::new_node_2(&raw mut (*this).graph, CommonOperatorBuilder::dead(&raw mut (*this).common));
        (*this).loop_tree = std::ptr::null_mut::<LoopTree>();
        TFGraph::set_end(&raw mut (*this).graph, (*this).end);
        TFGraph::set_start(&raw mut (*this).graph, (*this).start);
        (*this).leaf[0] = (*this).zero;
        (*this).leaf[1] = (*this).one;
        (*this).leaf[2] = (*this).half;
        (*this).leaf[3] = (*this).p0;
    }

    #[inline]
    pub unsafe fn op(this: *mut Self, count: i32, effect: bool) -> *const Operator {
        if effect {
            CommonOperatorBuilder::effect_phi(&raw mut (*this).common, count)
        } else {
            CommonOperatorBuilder::phi(&raw mut (*this).common, MachineRepresentation::Tagged, count)
        }
    }

    #[inline]
    pub unsafe fn return_(this: *mut Self, val: *mut Node, effect: *mut Node, control: *mut Node) -> *mut Node {
        let ret_ = TFGraph::new_node_node_node_node_16(
            &raw mut (*this).graph,
            CommonOperatorBuilder::return_(&raw mut (*this).common, 1),
            (*this).zero,
            val,
            effect,
            control,
        );
        Node::replace_input((*this).end, 0, ret_);
        ret_
    }

    #[inline]
    pub unsafe fn get_loop_tree(this: *mut Self) -> *mut LoopTree {
        if (*this).loop_tree.is_null() {
            if (*V8_FLAGS.p()).trace_turbo_graph.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    shl_4::<StdoutStream, *const AsRPO>(t.live(), &AsRPO::new(&raw const (*this).graph));
                }
            }
            rt::object!(zone = Zone::construct(Isolate::allocator((*this).isolate), c"GetLoopTree".as_ptr()));
            (*this).loop_tree =
                LoopFinder::build_loop_tree(&raw mut (*this).graph, &raw mut (*this).tick_counter, zone);
        }
        (*this).loop_tree
    }

    #[inline]
    pub unsafe fn check_loop(
        this: *mut Self,
        header: *mut *mut Node,
        header_count: i32,
        body: *mut *mut Node,
        body_count: i32,
    ) {
        let tree = Self::get_loop_tree(this);
        let loop_ = LoopTree::containing_loop(tree, *header.add(0));
        check_2!(loop_, c"loop");
        check!(
            header_count == LoopTreeLoop::header_size(loop_) as i32,
            c"header_count == static_cast<int>(loop->HeaderSize())"
        );
        for i in 0..header_count {
            // Each header node should be in the loop.
            let _cmp =
                cmp_eq_impl_ptr_2::<LoopTreeLoop>(loop_, LoopTree::containing_loop(tree, *header.offset(i as isize)));
            rt::check!(_cmp, v8_fatal, c"loop == tree->ContainingLoop(header[i])");
            Self::check_range_contains(this, LoopTree::header_nodes(tree, loop_), *header.offset(i as isize));
        }
        check_eq!(
            body_count,
            LoopTreeLoop::body_size(loop_) as i32,
            c"body_count == static_cast<int>(loop->BodySize())"
        );
        // TODO(turbofan): O(n^2) set equivalence in this test.
        for i in 0..body_count {
            // Each body node should be contained in the loop.
            check!(LoopTree::contains(tree, loop_, *body.offset(i as isize)), c"tree->Contains(loop, body[i])");
            Self::check_range_contains(this, LoopTree::body_nodes(tree, loop_), *body.offset(i as isize));
        }
    }

    #[inline]
    pub unsafe fn check_range_contains(this: *mut Self, range: iterator_range<*mut *mut Node>, node: *mut Node) {
        let _cmp = cmp_ne_impl_ptr::<*mut Node>(
            range.end(),
            find_ptr::<*mut *mut Node, *const *mut Node, *mut Node>(range.begin(), range.end(), &raw const node),
        );
        rt::check!(_cmp, v8_fatal, c"range.end() != std::find(range.begin(), range.end(), node)");
    }

    #[inline]
    pub unsafe fn check_nested_loops(this: *mut Self, chain: *mut *mut Node, chain_count: i32) {
        let tree = Self::get_loop_tree(this);
        for i in 0..chain_count {
            let header = *chain.offset(i as isize);
            // Each header should be in a loop.
            let loop_ = LoopTree::containing_loop(tree, header);
            check_2!(loop_, c"loop");
            // Check parentage.
            let parent: *mut LoopTreeLoop = if i == 0 {
                std::ptr::null_mut::<LoopTreeLoop>()
            } else {
                LoopTree::containing_loop(tree, *chain.offset((i - 1) as isize))
            };
            let _cmp = cmp_eq_impl_ptr_2::<LoopTreeLoop>(parent, LoopTreeLoop::parent(loop_));
            rt::check!(_cmp, v8_fatal, c"parent == loop->parent()");
            let mut j = i - 1;
            while j >= 0 {
                // This loop should be nested inside all the outer loops.
                let outer_header = *chain.offset(j as isize);
                let outer = LoopTree::containing_loop(tree, outer_header);
                check!(LoopTree::contains(tree, outer, header), c"tree->Contains(outer, header)");
                check!(!LoopTree::contains(tree, loop_, outer_header), c"!tree->Contains(loop, outer_header)");
                j -= 1;
            }
        }
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone }
}

impl rt::Destroy for LoopFinderTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoopFinderTester) { LoopFinderTester::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct While {
    pub t: *mut LoopFinderTester,
    pub branch: *mut Node,
    pub if_true: *mut Node,
    pub exit: *mut Node,
    pub loop_: *mut Node,
}

impl While {
    #[inline]
    pub unsafe fn construct(this: *mut Self, r: *mut LoopFinderTester, cond: *mut Node) {
        (*this).t = r;
        (*this).loop_ = TFGraph::new_node_node_operator_node(
            &raw mut (*(*this).t).graph,
            CommonOperatorBuilder::loop_(&raw mut (*(*this).t).common, 2, &FeedbackSource::new()),
            (*(*this).t).start,
            (*(*this).t).start,
        );
        (*this).branch = TFGraph::new_node_node_operator_node(
            &raw mut (*(*this).t).graph,
            CommonOperatorBuilder::branch(&raw mut (*(*this).t).common, BranchHint::None, BranchSemantics::Unspecified),
            cond,
            (*this).loop_,
        );
        (*this).if_true = TFGraph::new_node_operator_node(
            &raw mut (*(*this).t).graph,
            CommonOperatorBuilder::if_true(&raw mut (*(*this).t).common),
            (*this).branch,
        );
        (*this).exit = TFGraph::new_node_operator_node(
            &raw mut (*(*this).t).graph,
            CommonOperatorBuilder::if_false(&raw mut (*(*this).t).common),
            (*this).branch,
        );
        Node::replace_input((*this).loop_, 1, (*this).if_true);
    }

    #[inline]
    pub unsafe fn chain(this: *mut Self, control: *mut Node) { Node::replace_input((*this).loop_, 0, control); }

    #[inline]
    pub unsafe fn nest(this: *mut Self, that: *mut Self) {
        Node::replace_input((*that).loop_, 1, (*this).exit);
        Node::replace_input((*this).loop_, 0, (*that).if_true);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Counter {
    pub base: *mut Node,
    pub inc: *mut Node,
    pub phi: *mut Node,
    pub add: *mut Node,
}

impl Counter {
    #[inline]
    pub unsafe fn new(w: *mut While, b: i32, k: i32) -> Self {
        let mut this = Self {
            base: MachineGraph::int32_constant(&raw mut (*(*w).t).jsgraph.base, b),
            inc: MachineGraph::int32_constant(&raw mut (*(*w).t).jsgraph.base, k),
            phi: std::ptr::null_mut::<Node>(),
            add: std::ptr::null_mut::<Node>(),
        };
        Self::build(&raw mut this, w);
        this
    }

    #[inline]
    pub unsafe fn new_node(w: *mut While, b: *mut Node, k: *mut Node) -> Self {
        let mut this = Self { base: b, inc: k, phi: std::ptr::null_mut::<Node>(), add: std::ptr::null_mut::<Node>() };
        Self::build(&raw mut this, w);
        this
    }

    #[inline]
    pub unsafe fn build(this: *mut Self, w: *mut While) {
        (*this).phi = TFGraph::new_node_node_node_operator_3(
            &raw mut (*(*w).t).graph,
            LoopFinderTester::op((*w).t, 2, false),
            (*this).base,
            (*this).base,
            (*w).loop_,
        );
        (*this).add =
            TFGraph::new_node_node_operator_node(&raw mut (*(*w).t).graph, INT_ADD.p(), (*this).phi, (*this).inc);
        Node::replace_input((*this).phi, 1, (*this).add);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreLoop {
    pub base: *mut Node,
    pub val: *mut Node,
    pub phi: *mut Node,
    pub store: *mut Node,
}

impl StoreLoop {
    #[inline]
    pub unsafe fn new(w: *mut While) -> Self {
        let mut this = Self {
            base: TFGraph::start(&raw const (*(*w).t).graph),
            val: MachineGraph::int32_constant(&raw mut (*(*w).t).jsgraph.base, 13),
            phi: std::ptr::null_mut::<Node>(),
            store: std::ptr::null_mut::<Node>(),
        };
        Self::build(&raw mut this, w);
        this
    }

    #[inline]
    pub unsafe fn build(this: *mut Self, w: *mut While) {
        (*this).phi = TFGraph::new_node_node_node_operator_3(
            &raw mut (*(*w).t).graph,
            LoopFinderTester::op((*w).t, 2, true),
            (*this).base,
            (*this).base,
            (*w).loop_,
        );
        (*this).store = TFGraph::new_node_node_node_operator_3(
            &raw mut (*(*w).t).graph,
            STORE.p(),
            (*this).val,
            (*this).phi,
            (*w).loop_,
        );
        Node::replace_input((*this).phi, 1, (*this).store);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl LoopAnalysisTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const LOOP_ANALYSIS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }

    #[inline]
    pub unsafe fn run_edge_matrix2(this: *mut Self, i: i32) {
        check!(i >= 0 && i < 5, c"i >= 0 && i < 5");
        for j in 0..5i32 {
            for k in 0..5i32 {
                rt::object!(
                    t =
                        LoopFinderTester::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
                        )
                );
                let p1 = MachineGraph::int32_constant(&raw mut (*t).jsgraph.base, 11);
                let p2 = MachineGraph::int32_constant(&raw mut (*t).jsgraph.base, 22);
                let p3 = MachineGraph::int32_constant(&raw mut (*t).jsgraph.base, 33);
                // outer loop.
                let loop1 = TFGraph::new_node_node_operator_node(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::loop_(&raw mut (*t).common, 2, &FeedbackSource::new()),
                    (*t).start,
                    (*t).start,
                );
                let phi1 = TFGraph::new_node_node_node_operator_3(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::phi(&raw mut (*t).common, MachineRepresentation::Word32, 2),
                    (*t).one,
                    p1,
                    loop1,
                );
                let cond1 = TFGraph::new_node_node_operator_node(&raw mut (*t).graph, INT_ADD.p(), phi1, (*t).one);
                let branch1 = TFGraph::new_node_node_operator_node(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::branch(&raw mut (*t).common, BranchHint::None, BranchSemantics::Unspecified),
                    cond1,
                    loop1,
                );
                let if_true1 = TFGraph::new_node_operator_node(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::if_true(&raw mut (*t).common),
                    branch1,
                );
                let exit1 = TFGraph::new_node_operator_node(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::if_false(&raw mut (*t).common),
                    branch1,
                );
                // inner loop.
                let loop2 = TFGraph::new_node_node_operator_node(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::loop_(&raw mut (*t).common, 2, &FeedbackSource::new()),
                    if_true1,
                    (*t).start,
                );
                let phi2 = TFGraph::new_node_node_node_operator_3(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::phi(&raw mut (*t).common, MachineRepresentation::Word32, 2),
                    (*t).one,
                    p2,
                    loop2,
                );
                let cond2 = TFGraph::new_node_node_operator_node(&raw mut (*t).graph, INT_ADD.p(), phi2, p3);
                let branch2 = TFGraph::new_node_node_operator_node(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::branch(&raw mut (*t).common, BranchHint::None, BranchSemantics::Unspecified),
                    cond2,
                    loop2,
                );
                let if_true2 = TFGraph::new_node_operator_node(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::if_true(&raw mut (*t).common),
                    branch2,
                );
                let exit2 = TFGraph::new_node_operator_node(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::if_false(&raw mut (*t).common),
                    branch2,
                );
                Node::replace_input(loop2, 1, if_true2);
                Node::replace_input(loop1, 1, exit2);
                let zero = TFGraph::new_node_2(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::int32_constant(&raw mut (*t).common, 0),
                );
                let ret_ = TFGraph::new_node_node_node_node_16(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::return_(&raw mut (*t).common, 1),
                    zero,
                    phi1,
                    (*t).start,
                    exit1,
                );
                TFGraph::set_end(&raw mut (*t).graph, ret_);
                let mut choices: [*mut Node; 5] = [p1, phi1, cond1, phi2, cond2];
                Node::replace_uses(p1, *(&raw mut choices as *mut *mut Node).offset(i as isize));
                Node::replace_uses(p2, *(&raw mut choices as *mut *mut Node).offset(j as isize));
                Node::replace_uses(p3, *(&raw mut choices as *mut *mut Node).offset(k as isize));
                let mut header1: [*mut Node; 2] = [loop1, phi1];
                let mut body1: [*mut Node; 9] =
                    [cond1, branch1, if_true1, exit2, loop2, phi2, cond2, branch2, if_true2];
                LoopFinderTester::check_loop(
                    t,
                    &raw mut header1 as *mut *mut Node,
                    2,
                    &raw mut body1 as *mut *mut Node,
                    9,
                );
                let mut header2: [*mut Node; 2] = [loop2, phi2];
                let mut body2: [*mut Node; 3] = [cond2, branch2, if_true2];
                LoopFinderTester::check_loop(
                    t,
                    &raw mut header2 as *mut *mut Node,
                    2,
                    &raw mut body2 as *mut *mut Node,
                    3,
                );
                let mut chain: [*mut Node; 2] = [loop1, loop2];
                LoopFinderTester::check_nested_loops(t, &raw mut chain as *mut *mut Node, 2);
            }
        }
    }

    /// Generates a triply-nested loop with extra edges between the phis and
    /// conditions according to the edge choice parameters.
    #[inline]
    pub unsafe fn run_edge_matrix3(
        this: *mut Self,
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
        rt::object!(t = LoopFinderTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        let p1a = MachineGraph::int32_constant(&raw mut (*t).jsgraph.base, 11);
        let p1b = MachineGraph::int32_constant(&raw mut (*t).jsgraph.base, 22);
        let p1c = MachineGraph::int32_constant(&raw mut (*t).jsgraph.base, 33);
        let p2a = MachineGraph::int32_constant(&raw mut (*t).jsgraph.base, 44);
        let p2b = MachineGraph::int32_constant(&raw mut (*t).jsgraph.base, 55);
        let p2c = MachineGraph::int32_constant(&raw mut (*t).jsgraph.base, 66);
        let p3a = MachineGraph::int32_constant(&raw mut (*t).jsgraph.base, 77);
        let p3b = MachineGraph::int32_constant(&raw mut (*t).jsgraph.base, 88);
        let p3c = MachineGraph::int32_constant(&raw mut (*t).jsgraph.base, 99);
        // L1 depth = 0
        let loop1 = TFGraph::new_node_node_operator_node(
            &raw mut (*t).graph,
            CommonOperatorBuilder::loop_(&raw mut (*t).common, 2, &FeedbackSource::new()),
            (*t).start,
            (*t).start,
        );
        let phi1 = TFGraph::new_node_node_node_operator_3(
            &raw mut (*t).graph,
            CommonOperatorBuilder::phi(&raw mut (*t).common, MachineRepresentation::Word32, 2),
            p1a,
            p1c,
            loop1,
        );
        let cond1 = TFGraph::new_node_node_operator_node(&raw mut (*t).graph, INT_ADD.p(), phi1, p1b);
        let branch1 = TFGraph::new_node_node_operator_node(
            &raw mut (*t).graph,
            CommonOperatorBuilder::branch(&raw mut (*t).common, BranchHint::None, BranchSemantics::Unspecified),
            cond1,
            loop1,
        );
        let if_true1 = TFGraph::new_node_operator_node(
            &raw mut (*t).graph,
            CommonOperatorBuilder::if_true(&raw mut (*t).common),
            branch1,
        );
        let exit1 = TFGraph::new_node_operator_node(
            &raw mut (*t).graph,
            CommonOperatorBuilder::if_false(&raw mut (*t).common),
            branch1,
        );
        // L2 depth = 1
        let loop2 = TFGraph::new_node_node_operator_node(
            &raw mut (*t).graph,
            CommonOperatorBuilder::loop_(&raw mut (*t).common, 2, &FeedbackSource::new()),
            if_true1,
            (*t).start,
        );
        let phi2 = TFGraph::new_node_node_node_operator_3(
            &raw mut (*t).graph,
            CommonOperatorBuilder::phi(&raw mut (*t).common, MachineRepresentation::Word32, 2),
            p2a,
            p2c,
            loop2,
        );
        let cond2 = TFGraph::new_node_node_operator_node(&raw mut (*t).graph, INT_ADD.p(), phi2, p2b);
        let branch2 = TFGraph::new_node_node_operator_node(
            &raw mut (*t).graph,
            CommonOperatorBuilder::branch(&raw mut (*t).common, BranchHint::None, BranchSemantics::Unspecified),
            cond2,
            loop2,
        );
        let if_true2 = TFGraph::new_node_operator_node(
            &raw mut (*t).graph,
            CommonOperatorBuilder::if_true(&raw mut (*t).common),
            branch2,
        );
        let exit2 = TFGraph::new_node_operator_node(
            &raw mut (*t).graph,
            CommonOperatorBuilder::if_false(&raw mut (*t).common),
            branch2,
        );
        // L3 depth = 2
        let loop3 = TFGraph::new_node_node_operator_node(
            &raw mut (*t).graph,
            CommonOperatorBuilder::loop_(&raw mut (*t).common, 2, &FeedbackSource::new()),
            if_true2,
            (*t).start,
        );
        let phi3 = TFGraph::new_node_node_node_operator_3(
            &raw mut (*t).graph,
            CommonOperatorBuilder::phi(&raw mut (*t).common, MachineRepresentation::Word32, 2),
            p3a,
            p3c,
            loop3,
        );
        let cond3 = TFGraph::new_node_node_operator_node(&raw mut (*t).graph, INT_ADD.p(), phi3, p3b);
        let branch3 = TFGraph::new_node_node_operator_node(
            &raw mut (*t).graph,
            CommonOperatorBuilder::branch(&raw mut (*t).common, BranchHint::None, BranchSemantics::Unspecified),
            cond3,
            loop3,
        );
        let if_true3 = TFGraph::new_node_operator_node(
            &raw mut (*t).graph,
            CommonOperatorBuilder::if_true(&raw mut (*t).common),
            branch3,
        );
        let exit3 = TFGraph::new_node_operator_node(
            &raw mut (*t).graph,
            CommonOperatorBuilder::if_false(&raw mut (*t).common),
            branch3,
        );
        Node::replace_input(loop3, 1, if_true3);
        Node::replace_input(loop2, 1, exit3);
        Node::replace_input(loop1, 1, exit2);
        let zero =
            TFGraph::new_node_2(&raw mut (*t).graph, CommonOperatorBuilder::int32_constant(&raw mut (*t).common, 0));
        let ret_ = TFGraph::new_node_node_node_node_16(
            &raw mut (*t).graph,
            CommonOperatorBuilder::return_(&raw mut (*t).common, 1),
            zero,
            phi1,
            (*t).start,
            exit1,
        );
        TFGraph::set_end(&raw mut (*t).graph, ret_);
        // Mutate the graph according to the edge choices.

        let mut o1: [*mut Node; 1] = [(*t).one];
        let mut o2: [*mut Node; 3] = [(*t).one, phi1, cond1];
        let mut o3: [*mut Node; 5] = [(*t).one, phi1, cond1, phi2, cond2];
        Node::replace_uses(p1a, *(&raw mut o1 as *mut *mut Node).offset(c1a as isize));
        Node::replace_uses(p1b, *(&raw mut o1 as *mut *mut Node).offset(c1b as isize));
        Node::replace_uses(p2a, *(&raw mut o2 as *mut *mut Node).offset(c2a as isize));
        Node::replace_uses(p2b, *(&raw mut o2 as *mut *mut Node).offset(c2b as isize));
        Node::replace_uses(p3a, *(&raw mut o3 as *mut *mut Node).offset(c3a as isize));
        Node::replace_uses(p3b, *(&raw mut o3 as *mut *mut Node).offset(c3b as isize));
        let mut l2: [*mut Node; 4] = [phi1, cond1, phi2, cond2];
        let mut l3: [*mut Node; 6] = [phi1, cond1, phi2, cond2, phi3, cond3];
        Node::replace_uses(p1c, *(&raw mut l2 as *mut *mut Node).offset(c1c as isize));
        Node::replace_uses(p2c, *(&raw mut l3 as *mut *mut Node).offset(c2c as isize));
        Node::replace_uses(p3c, *(&raw mut l3 as *mut *mut Node).offset(c3c as isize));
        // Run the tests and verify loop structure.

        let mut chain: [*mut Node; 3] = [loop1, loop2, loop3];
        LoopFinderTester::check_nested_loops(t, &raw mut chain as *mut *mut Node, 3);
        let mut header1: [*mut Node; 2] = [loop1, phi1];
        let mut body1: [*mut Node; 15] = [
            cond1, branch1, if_true1, exit2, loop2, phi2, cond2, branch2, if_true2, exit3, loop3, phi3, cond3, branch3,
            if_true3,
        ];
        LoopFinderTester::check_loop(t, &raw mut header1 as *mut *mut Node, 2, &raw mut body1 as *mut *mut Node, 15);
        let mut header2: [*mut Node; 2] = [loop2, phi2];
        let mut body2: [*mut Node; 9] = [cond2, branch2, if_true2, exit3, loop3, phi3, cond3, branch3, if_true3];
        LoopFinderTester::check_loop(t, &raw mut header2 as *mut *mut Node, 2, &raw mut body2 as *mut *mut Node, 9);
        let mut header3: [*mut Node; 2] = [loop3, phi3];
        let mut body3: [*mut Node; 3] = [cond3, branch3, if_true3];
        LoopFinderTester::check_loop(t, &raw mut header3 as *mut *mut Node, 2, &raw mut body3 as *mut *mut Node, 3);
    }

    /// Runs all combinations with a fixed {i}.
    #[inline]
    pub unsafe fn run_edge_matrix3_i(this: *mut Self, i: i32) {
        for a in 0..1i32 {
            for b in 0..1i32 {
                for c in 0..4i32 {
                    for d in 0..3i32 {
                        for e in 0..3i32 {
                            for f in 0..6i32 {
                                for g in 0..5i32 {
                                    for h in 0..5i32 {
                                        Self::run_edge_matrix3(this, a, b, c, d, e, f, g, h, i);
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
    pub unsafe fn run_many_chained_loops_i(this: *mut Self, count: i32) {
        rt::object!(t = LoopFinderTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        let nodes = Zone::allocate_array::<*mut Node>(LoopFinderTester::zone(t), count.wrapping_mul(4) as usize);
        let _11 = MachineGraph::int32_constant(&raw mut (*t).jsgraph.base, 11);
        let _12 = MachineGraph::int32_constant(&raw mut (*t).jsgraph.base, 12);
        let mut last = (*t).start;
        // Build loops.
        for i in 0..count {
            let loop_ = TFGraph::new_node_node_operator_node(
                &raw mut (*t).graph,
                CommonOperatorBuilder::loop_(&raw mut (*t).common, 2, &FeedbackSource::new()),
                last,
                (*t).start,
            );
            let phi = TFGraph::new_node_node_node_operator_3(
                &raw mut (*t).graph,
                CommonOperatorBuilder::phi(&raw mut (*t).common, MachineRepresentation::Word32, 2),
                _11,
                _12,
                loop_,
            );
            let branch = TFGraph::new_node_node_operator_node(
                &raw mut (*t).graph,
                CommonOperatorBuilder::branch(&raw mut (*t).common, BranchHint::None, BranchSemantics::Unspecified),
                phi,
                loop_,
            );
            let if_true = TFGraph::new_node_operator_node(
                &raw mut (*t).graph,
                CommonOperatorBuilder::if_true(&raw mut (*t).common),
                branch,
            );
            let exit = TFGraph::new_node_operator_node(
                &raw mut (*t).graph,
                CommonOperatorBuilder::if_false(&raw mut (*t).common),
                branch,
            );
            Node::replace_input(loop_, 1, if_true);
            *nodes.offset(i.wrapping_mul(4) as isize) = loop_;
            *nodes.offset(i.wrapping_mul(4).wrapping_add(1) as isize) = phi;
            *nodes.offset(i.wrapping_mul(4).wrapping_add(2) as isize) = branch;
            *nodes.offset(i.wrapping_mul(4).wrapping_add(3) as isize) = if_true;
            last = exit;
        }
        let zero =
            TFGraph::new_node_2(&raw mut (*t).graph, CommonOperatorBuilder::int32_constant(&raw mut (*t).common, 0));
        let ret_ = TFGraph::new_node_node_node_node_16(
            &raw mut (*t).graph,
            CommonOperatorBuilder::return_(&raw mut (*t).common, 1),
            zero,
            (*t).p0,
            (*t).start,
            last,
        );
        TFGraph::set_end(&raw mut (*t).graph, ret_);
        // Verify loops.
        for i in 0..count {
            LoopFinderTester::check_loop(
                t,
                nodes.offset(i.wrapping_mul(4) as isize),
                2,
                nodes.offset(i.wrapping_mul(4) as isize).add(2),
                2,
            );
        }
    }

    #[inline]
    pub unsafe fn run_many_nested_loops_i(this: *mut Self, count: i32) {
        rt::object!(t = LoopFinderTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        let nodes = Zone::allocate_array::<*mut Node>(LoopFinderTester::zone(t), count.wrapping_mul(5) as usize);
        let _11 = MachineGraph::int32_constant(&raw mut (*t).jsgraph.base, 11);
        let _12 = MachineGraph::int32_constant(&raw mut (*t).jsgraph.base, 12);
        let mut outer: *mut Node = std::ptr::null_mut::<Node>();
        let mut entry = (*t).start;
        // Build loops.
        let zero =
            TFGraph::new_node_2(&raw mut (*t).graph, CommonOperatorBuilder::int32_constant(&raw mut (*t).common, 0));
        for i in 0..count {
            let loop_ = TFGraph::new_node_node_operator_node(
                &raw mut (*t).graph,
                CommonOperatorBuilder::loop_(&raw mut (*t).common, 2, &FeedbackSource::new()),
                entry,
                (*t).start,
            );
            let phi = TFGraph::new_node_node_node_operator_3(
                &raw mut (*t).graph,
                CommonOperatorBuilder::phi(&raw mut (*t).common, MachineRepresentation::Word32, 2),
                _11,
                _12,
                loop_,
            );
            let branch = TFGraph::new_node_node_operator_node(
                &raw mut (*t).graph,
                CommonOperatorBuilder::branch(&raw mut (*t).common, BranchHint::None, BranchSemantics::Unspecified),
                phi,
                loop_,
            );
            let if_true = TFGraph::new_node_operator_node(
                &raw mut (*t).graph,
                CommonOperatorBuilder::if_true(&raw mut (*t).common),
                branch,
            );
            let exit = TFGraph::new_node_operator_node(
                &raw mut (*t).graph,
                CommonOperatorBuilder::if_false(&raw mut (*t).common),
                branch,
            );
            *nodes.offset(i.wrapping_mul(5) as isize) = exit; // outside
            *nodes.offset(i.wrapping_mul(5).wrapping_add(1) as isize) = loop_; // header
            *nodes.offset(i.wrapping_mul(5).wrapping_add(2) as isize) = phi; // header
            *nodes.offset(i.wrapping_mul(5).wrapping_add(3) as isize) = branch; // body
            *nodes.offset(i.wrapping_mul(5).wrapping_add(4) as isize) = if_true; // body
            if !outer.is_null() {
                // inner loop.
                Node::replace_input(outer, 1, exit);
            } else {
                // outer loop.
                let ret_ = TFGraph::new_node_node_node_node_16(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::return_(&raw mut (*t).common, 1),
                    zero,
                    (*t).p0,
                    (*t).start,
                    exit,
                );
                TFGraph::set_end(&raw mut (*t).graph, ret_);
            }
            outer = loop_;
            entry = if_true;
        }
        Node::replace_input(outer, 1, entry); // innermost loop.
        // Verify loops.
        for i in 0..count {
            let k = i.wrapping_mul(5);
            LoopFinderTester::check_loop(
                t,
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestVtable {
        destroy: LoopAnalysisTest::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTest::destroy(p0);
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
pub struct LoopAnalysisTestLaLoop1Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaLoop1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // One loop.
        rt::object!(t = LoopFinderTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        rt::local!(w = While::construct(t, (*t).p0));
        LoopFinderTester::return_(t, (*t).p0, (*t).start, (*w).exit);
        let mut chain: [*mut Node; 1] = [(*w).loop_];
        LoopFinderTester::check_nested_loops(t, &raw mut chain as *mut *mut Node, 1);
        let mut header: [*mut Node; 1] = [(*w).loop_];
        let mut body: [*mut Node; 2] = [(*w).branch, (*w).if_true];
        LoopFinderTester::check_loop(t, &raw mut header as *mut *mut Node, 1, &raw mut body as *mut *mut Node, 2);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaLoop1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaLoop1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    508,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                508,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                508,
            ),
            UniquePtrLoopAnalysisTestLaLoop1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaLoop1Test>>(
                    TestFactoryImplVtable::<LoopAnalysisTestLaLoop1Test>::new_loop_analysis_test_la_loop1_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaLoop1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_LOOP1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
        type_info: std::ptr::null(),
        slots: LoopAnalysisTestLaLoop1TestVtable {
            destroy: LoopAnalysisTestLaLoop1Test::destroy,
            delete: |p0| unsafe {
                LoopAnalysisTestLaLoop1Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LoopAnalysisTestLaLoop1Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaLoop1phiTest {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaLoop1phiTest {
    pub unsafe fn test_body(this: *mut Self) {
        // One loop with a simple phi.
        rt::object!(t = LoopFinderTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        rt::local!(w = While::construct(t, (*t).p0));
        let phi = TFGraph::new_node_node_node_operator_3(
            &raw mut (*t).graph,
            CommonOperatorBuilder::phi(&raw mut (*t).common, MachineRepresentation::Tagged, 2),
            (*t).zero,
            (*t).one,
            (*w).loop_,
        );
        LoopFinderTester::return_(t, phi, (*t).start, (*w).exit);
        let mut chain: [*mut Node; 1] = [(*w).loop_];
        LoopFinderTester::check_nested_loops(t, &raw mut chain as *mut *mut Node, 1);
        let mut header: [*mut Node; 2] = [(*w).loop_, phi];
        let mut body: [*mut Node; 2] = [(*w).branch, (*w).if_true];
        LoopFinderTester::check_loop(t, &raw mut header as *mut *mut Node, 2, &raw mut body as *mut *mut Node, 2);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_LOOP1PHI_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_loop1phi_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_LOOP1PHI_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaLoop1phiTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaLoop1phi".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    522,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                522,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                522,
            ),
            UniquePtrLoopAnalysisTestLaLoop1phiTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaLoop1phiTest>>(
                    TestFactoryImplVtable::<LoopAnalysisTestLaLoop1phiTest>::new_loop_analysis_test_la_loop1phi_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaLoop1phiTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_LOOP1PHI_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
        type_info: std::ptr::null(),
        slots: LoopAnalysisTestLaLoop1phiTestVtable {
            destroy: LoopAnalysisTestLaLoop1phiTest::destroy,
            delete: |p0| unsafe {
                LoopAnalysisTestLaLoop1phiTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LoopAnalysisTestLaLoop1phiTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaLoop1cTest {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaLoop1cTest {
    pub unsafe fn test_body(this: *mut Self) {
        // One loop with a counter.
        rt::object!(t = LoopFinderTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        rt::local!(w = While::construct(t, (*t).p0));
        let c = Counter::new(w, 0, 1);
        LoopFinderTester::return_(t, c.phi, (*t).start, (*w).exit);
        let mut chain: [*mut Node; 1] = [(*w).loop_];
        LoopFinderTester::check_nested_loops(t, &raw mut chain as *mut *mut Node, 1);
        let mut header: [*mut Node; 2] = [(*w).loop_, c.phi];
        let mut body: [*mut Node; 3] = [(*w).branch, (*w).if_true, c.add];
        LoopFinderTester::check_loop(t, &raw mut header as *mut *mut Node, 2, &raw mut body as *mut *mut Node, 3);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_LOOP1C_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_loop1c_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_LOOP1C_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaLoop1cTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaLoop1c".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    538,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                538,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                538,
            ),
            UniquePtrLoopAnalysisTestLaLoop1cTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaLoop1cTest>>(
                    TestFactoryImplVtable::<LoopAnalysisTestLaLoop1cTest>::new_loop_analysis_test_la_loop1c_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaLoop1cTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_LOOP1C_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
        type_info: std::ptr::null(),
        slots: LoopAnalysisTestLaLoop1cTestVtable {
            destroy: LoopAnalysisTestLaLoop1cTest::destroy,
            delete: |p0| unsafe {
                LoopAnalysisTestLaLoop1cTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LoopAnalysisTestLaLoop1cTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaLoop1eTest {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaLoop1eTest {
    pub unsafe fn test_body(this: *mut Self) {
        // One loop with an effect phi.
        rt::object!(t = LoopFinderTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        rt::local!(w = While::construct(t, (*t).p0));
        let c = StoreLoop::new(w);
        LoopFinderTester::return_(t, (*t).p0, c.phi, (*w).exit);
        let mut chain: [*mut Node; 1] = [(*w).loop_];
        LoopFinderTester::check_nested_loops(t, &raw mut chain as *mut *mut Node, 1);
        let mut header: [*mut Node; 2] = [(*w).loop_, c.phi];
        let mut body: [*mut Node; 3] = [(*w).branch, (*w).if_true, c.store];
        LoopFinderTester::check_loop(t, &raw mut header as *mut *mut Node, 2, &raw mut body as *mut *mut Node, 3);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_LOOP1E_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_loop1e_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_LOOP1E_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaLoop1eTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaLoop1e".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    553,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                553,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                553,
            ),
            UniquePtrLoopAnalysisTestLaLoop1eTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaLoop1eTest>>(
                    TestFactoryImplVtable::<LoopAnalysisTestLaLoop1eTest>::new_loop_analysis_test_la_loop1e_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaLoop1eTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_LOOP1E_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
        type_info: std::ptr::null(),
        slots: LoopAnalysisTestLaLoop1eTestVtable {
            destroy: LoopAnalysisTestLaLoop1eTest::destroy,
            delete: |p0| unsafe {
                LoopAnalysisTestLaLoop1eTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LoopAnalysisTestLaLoop1eTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaLoop1dTest {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaLoop1dTest {
    pub unsafe fn test_body(this: *mut Self) {
        // One loop with two counters.
        rt::object!(t = LoopFinderTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        rt::local!(w = While::construct(t, (*t).p0));
        let c1 = Counter::new(w, 0, 1);
        let c2 = Counter::new(w, 1, 1);
        LoopFinderTester::return_(
            t,
            TFGraph::new_node_node_operator_node(&raw mut (*t).graph, INT_ADD.p(), c1.phi, c2.phi),
            (*t).start,
            (*w).exit,
        );
        let mut chain: [*mut Node; 1] = [(*w).loop_];
        LoopFinderTester::check_nested_loops(t, &raw mut chain as *mut *mut Node, 1);
        let mut header: [*mut Node; 3] = [(*w).loop_, c1.phi, c2.phi];
        let mut body: [*mut Node; 4] = [(*w).branch, (*w).if_true, c1.add, c2.add];
        LoopFinderTester::check_loop(t, &raw mut header as *mut *mut Node, 3, &raw mut body as *mut *mut Node, 4);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_LOOP1D_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_loop1d_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_LOOP1D_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaLoop1dTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaLoop1d".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    568,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                568,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                568,
            ),
            UniquePtrLoopAnalysisTestLaLoop1dTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaLoop1dTest>>(
                    TestFactoryImplVtable::<LoopAnalysisTestLaLoop1dTest>::new_loop_analysis_test_la_loop1d_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaLoop1dTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_LOOP1D_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
        type_info: std::ptr::null(),
        slots: LoopAnalysisTestLaLoop1dTestVtable {
            destroy: LoopAnalysisTestLaLoop1dTest::destroy,
            delete: |p0| unsafe {
                LoopAnalysisTestLaLoop1dTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LoopAnalysisTestLaLoop1dTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaLoop2Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaLoop2Test {
    pub unsafe fn test_body(this: *mut Self) {
        // One loop following another.
        rt::object!(t = LoopFinderTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        rt::local!(w1 = While::construct(t, (*t).p0));
        rt::local!(w2 = While::construct(t, (*t).p0));
        While::chain(w2, (*w1).exit);
        LoopFinderTester::return_(t, (*t).p0, (*t).start, (*w2).exit);
        {
            let mut chain: [*mut Node; 1] = [(*w1).loop_];
            LoopFinderTester::check_nested_loops(t, &raw mut chain as *mut *mut Node, 1);
            let mut header: [*mut Node; 1] = [(*w1).loop_];
            let mut body: [*mut Node; 2] = [(*w1).branch, (*w1).if_true];
            LoopFinderTester::check_loop(t, &raw mut header as *mut *mut Node, 1, &raw mut body as *mut *mut Node, 2);
        }
        let mut chain: [*mut Node; 1] = [(*w2).loop_];
        LoopFinderTester::check_nested_loops(t, &raw mut chain as *mut *mut Node, 1);
        let mut header: [*mut Node; 1] = [(*w2).loop_];
        let mut body: [*mut Node; 2] = [(*w2).branch, (*w2).if_true];
        LoopFinderTester::check_loop(t, &raw mut header as *mut *mut Node, 1, &raw mut body as *mut *mut Node, 2);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_LOOP2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_loop2_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_LOOP2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaLoop2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaLoop2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    584,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                584,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                584,
            ),
            UniquePtrLoopAnalysisTestLaLoop2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaLoop2Test>>(
                    TestFactoryImplVtable::<LoopAnalysisTestLaLoop2Test>::new_loop_analysis_test_la_loop2_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaLoop2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_LOOP2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
        type_info: std::ptr::null(),
        slots: LoopAnalysisTestLaLoop2TestVtable {
            destroy: LoopAnalysisTestLaLoop2Test::destroy,
            delete: |p0| unsafe {
                LoopAnalysisTestLaLoop2Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LoopAnalysisTestLaLoop2Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaLoop2cTest {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaLoop2cTest {
    pub unsafe fn test_body(this: *mut Self) {
        // One loop following another, each with counters.
        rt::object!(t = LoopFinderTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        rt::local!(w1 = While::construct(t, (*t).p0));
        rt::local!(w2 = While::construct(t, (*t).p0));
        let c1 = Counter::new(w1, 0, 1);
        let c2 = Counter::new(w2, 0, 1);
        While::chain(w2, (*w1).exit);
        LoopFinderTester::return_(
            t,
            TFGraph::new_node_node_operator_node(&raw mut (*t).graph, INT_ADD.p(), c1.phi, c2.phi),
            (*t).start,
            (*w2).exit,
        );
        {
            let mut chain: [*mut Node; 1] = [(*w1).loop_];
            LoopFinderTester::check_nested_loops(t, &raw mut chain as *mut *mut Node, 1);
            let mut header: [*mut Node; 2] = [(*w1).loop_, c1.phi];
            let mut body: [*mut Node; 3] = [(*w1).branch, (*w1).if_true, c1.add];
            LoopFinderTester::check_loop(t, &raw mut header as *mut *mut Node, 2, &raw mut body as *mut *mut Node, 3);
        }
        let mut chain: [*mut Node; 1] = [(*w2).loop_];
        LoopFinderTester::check_nested_loops(t, &raw mut chain as *mut *mut Node, 1);
        let mut header: [*mut Node; 2] = [(*w2).loop_, c2.phi];
        let mut body: [*mut Node; 3] = [(*w2).branch, (*w2).if_true, c2.add];
        LoopFinderTester::check_loop(t, &raw mut header as *mut *mut Node, 2, &raw mut body as *mut *mut Node, 3);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_LOOP2C_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_loop2c_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_LOOP2C_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaLoop2cTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaLoop2c".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    611,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                611,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                611,
            ),
            UniquePtrLoopAnalysisTestLaLoop2cTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaLoop2cTest>>(
                    TestFactoryImplVtable::<LoopAnalysisTestLaLoop2cTest>::new_loop_analysis_test_la_loop2c_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaLoop2cTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_LOOP2C_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
        type_info: std::ptr::null(),
        slots: LoopAnalysisTestLaLoop2cTestVtable {
            destroy: LoopAnalysisTestLaLoop2cTest::destroy,
            delete: |p0| unsafe {
                LoopAnalysisTestLaLoop2cTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LoopAnalysisTestLaLoop2cTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaLoop2ccTest {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaLoop2ccTest {
    pub unsafe fn test_body(this: *mut Self) {
        // One loop following another; second loop uses phi from first.
        for i in 0..8i32 {
            rt::object!(t = LoopFinderTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
            rt::local!(w1 = While::construct(t, (*t).p0));
            rt::local!(w2 = While::construct(t, (*t).p0));
            let c1 = Counter::new(w1, 0, 1);
            // various usage scenarios for the second loop.
            let c2 = Counter::new_node(
                w2,
                if (i & 1) != 0 { (*t).p0 } else { c1.phi },
                if (i & 2) != 0 { (*t).p0 } else { c1.phi },
            );
            if (i & 3) != 0 {
                Node::replace_input((*w2).branch, 0, c1.phi);
            }
            While::chain(w2, (*w1).exit);
            LoopFinderTester::return_(
                t,
                TFGraph::new_node_node_operator_node(&raw mut (*t).graph, INT_ADD.p(), c1.phi, c2.phi),
                (*t).start,
                (*w2).exit,
            );
            {
                let mut chain: [*mut Node; 1] = [(*w1).loop_];
                LoopFinderTester::check_nested_loops(t, &raw mut chain as *mut *mut Node, 1);
                let mut header: [*mut Node; 2] = [(*w1).loop_, c1.phi];
                let mut body: [*mut Node; 3] = [(*w1).branch, (*w1).if_true, c1.add];
                LoopFinderTester::check_loop(
                    t,
                    &raw mut header as *mut *mut Node,
                    2,
                    &raw mut body as *mut *mut Node,
                    3,
                );
            }
            let mut chain: [*mut Node; 1] = [(*w2).loop_];
            LoopFinderTester::check_nested_loops(t, &raw mut chain as *mut *mut Node, 1);
            let mut header: [*mut Node; 2] = [(*w2).loop_, c2.phi];
            let mut body: [*mut Node; 3] = [(*w2).branch, (*w2).if_true, c2.add];
            LoopFinderTester::check_loop(t, &raw mut header as *mut *mut Node, 2, &raw mut body as *mut *mut Node, 3);
        }
    }
}

pub static LOOP_ANALYSIS_TEST_LA_LOOP2CC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_loop2cc_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_LOOP2CC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaLoop2ccTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaLoop2cc".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    640,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                640,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                640,
            ),
            UniquePtrLoopAnalysisTestLaLoop2ccTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaLoop2ccTest>>(
                    TestFactoryImplVtable::<LoopAnalysisTestLaLoop2ccTest>::new_loop_analysis_test_la_loop2cc_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaLoop2ccTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_LOOP2CC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
        type_info: std::ptr::null(),
        slots: LoopAnalysisTestLaLoop2ccTestVtable {
            destroy: LoopAnalysisTestLaLoop2ccTest::destroy,
            delete: |p0| unsafe {
                LoopAnalysisTestLaLoop2ccTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LoopAnalysisTestLaLoop2ccTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaNestedLoop1Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaNestedLoop1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // One loop nested in another.
        rt::object!(t = LoopFinderTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        rt::local!(w1 = While::construct(t, (*t).p0));
        rt::local!(w2 = While::construct(t, (*t).p0));
        While::nest(w2, w1);
        LoopFinderTester::return_(t, (*t).p0, (*t).start, (*w1).exit);
        let mut chain: [*mut Node; 2] = [(*w1).loop_, (*w2).loop_];
        LoopFinderTester::check_nested_loops(t, &raw mut chain as *mut *mut Node, 2);
        let mut h1: [*mut Node; 1] = [(*w1).loop_];
        let mut b1: [*mut Node; 6] =
            [(*w1).branch, (*w1).if_true, (*w2).loop_, (*w2).branch, (*w2).if_true, (*w2).exit];
        LoopFinderTester::check_loop(t, &raw mut h1 as *mut *mut Node, 1, &raw mut b1 as *mut *mut Node, 6);
        let mut h2: [*mut Node; 1] = [(*w2).loop_];
        let mut b2: [*mut Node; 2] = [(*w2).branch, (*w2).if_true];
        LoopFinderTester::check_loop(t, &raw mut h2 as *mut *mut Node, 1, &raw mut b2 as *mut *mut Node, 2);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_NESTED_LOOP1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_nested_loop1_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_NESTED_LOOP1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaNestedLoop1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaNestedLoop1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    675,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                675,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                675,
            ),
            UniquePtrLoopAnalysisTestLaNestedLoop1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaNestedLoop1Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaNestedLoop1Test>::new_loop_analysis_test_la_nested_loop1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaNestedLoop1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_NESTED_LOOP1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaNestedLoop1TestVtable {
        destroy: LoopAnalysisTestLaNestedLoop1Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaNestedLoop1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaNestedLoop1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaNestedLoop1cTest {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaNestedLoop1cTest {
    pub unsafe fn test_body(this: *mut Self) {
        // One loop nested in another, each with a counter.
        rt::object!(t = LoopFinderTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        rt::local!(w1 = While::construct(t, (*t).p0));
        rt::local!(w2 = While::construct(t, (*t).p0));
        let c1 = Counter::new(w1, 0, 1);
        let c2 = Counter::new(w2, 0, 1);
        Node::replace_input((*w2).branch, 0, c2.phi);
        While::nest(w2, w1);
        LoopFinderTester::return_(t, c1.phi, (*t).start, (*w1).exit);
        let mut chain: [*mut Node; 2] = [(*w1).loop_, (*w2).loop_];
        LoopFinderTester::check_nested_loops(t, &raw mut chain as *mut *mut Node, 2);
        let mut h1: [*mut Node; 2] = [(*w1).loop_, c1.phi];
        let mut b1: [*mut Node; 9] =
            [(*w1).branch, (*w1).if_true, (*w2).loop_, (*w2).branch, (*w2).if_true, (*w2).exit, c2.phi, c1.add, c2.add];
        LoopFinderTester::check_loop(t, &raw mut h1 as *mut *mut Node, 2, &raw mut b1 as *mut *mut Node, 9);
        let mut h2: [*mut Node; 2] = [(*w2).loop_, c2.phi];
        let mut b2: [*mut Node; 3] = [(*w2).branch, (*w2).if_true, c2.add];
        LoopFinderTester::check_loop(t, &raw mut h2 as *mut *mut Node, 2, &raw mut b2 as *mut *mut Node, 3);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_NESTED_LOOP1C_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_nested_loop1c_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_NESTED_LOOP1C_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaNestedLoop1cTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaNestedLoop1c".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    695,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                695,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                695,
            ),
            UniquePtrLoopAnalysisTestLaNestedLoop1cTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaNestedLoop1cTest>>(TestFactoryImplVtable::<LoopAnalysisTestLaNestedLoop1cTest>::new_loop_analysis_test_la_nested_loop1c_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaNestedLoop1cTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_NESTED_LOOP1C_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaNestedLoop1cTestVtable {
        destroy: LoopAnalysisTestLaNestedLoop1cTest::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaNestedLoop1cTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaNestedLoop1cTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaNestedLoop1xTest {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaNestedLoop1xTest {
    pub unsafe fn test_body(this: *mut Self) {
        // One loop nested in another.
        rt::object!(t = LoopFinderTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        rt::local!(w1 = While::construct(t, (*t).p0));
        rt::local!(w2 = While::construct(t, (*t).p0));
        While::nest(w2, w1);
        let op = CommonOperatorBuilder::phi(&raw mut (*t).common, MachineRepresentation::Word32, 2);
        let p1a = TFGraph::new_node_node_node_operator_3(&raw mut (*t).graph, op, (*t).p0, (*t).p0, (*w1).loop_);
        let p1b = TFGraph::new_node_node_node_operator_3(&raw mut (*t).graph, op, (*t).p0, (*t).p0, (*w1).loop_);
        let p2a = TFGraph::new_node_node_node_operator_3(&raw mut (*t).graph, op, p1a, (*t).p0, (*w2).loop_);
        let p2b = TFGraph::new_node_node_node_operator_3(&raw mut (*t).graph, op, p1b, (*t).p0, (*w2).loop_);
        Node::replace_input(p1a, 1, p2b);
        Node::replace_input(p1b, 1, p2a);
        Node::replace_input(p2a, 1, p2b);
        Node::replace_input(p2b, 1, p2a);
        LoopFinderTester::return_(t, (*t).p0, (*t).start, (*w1).exit);
        let mut chain: [*mut Node; 2] = [(*w1).loop_, (*w2).loop_];
        LoopFinderTester::check_nested_loops(t, &raw mut chain as *mut *mut Node, 2);
        let mut h1: [*mut Node; 3] = [(*w1).loop_, p1a, p1b];
        let mut b1: [*mut Node; 8] =
            [(*w1).branch, (*w1).if_true, (*w2).loop_, p2a, p2b, (*w2).branch, (*w2).if_true, (*w2).exit];
        LoopFinderTester::check_loop(t, &raw mut h1 as *mut *mut Node, 3, &raw mut b1 as *mut *mut Node, 8);
        let mut h2: [*mut Node; 3] = [(*w2).loop_, p2a, p2b];
        let mut b2: [*mut Node; 2] = [(*w2).branch, (*w2).if_true];
        LoopFinderTester::check_loop(t, &raw mut h2 as *mut *mut Node, 3, &raw mut b2 as *mut *mut Node, 2);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_NESTED_LOOP1X_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_nested_loop1x_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_NESTED_LOOP1X_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaNestedLoop1xTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaNestedLoop1x".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    719,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                719,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                719,
            ),
            UniquePtrLoopAnalysisTestLaNestedLoop1xTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaNestedLoop1xTest>>(TestFactoryImplVtable::<LoopAnalysisTestLaNestedLoop1xTest>::new_loop_analysis_test_la_nested_loop1x_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaNestedLoop1xTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_NESTED_LOOP1X_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaNestedLoop1xTestVtable {
        destroy: LoopAnalysisTestLaNestedLoop1xTest::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaNestedLoop1xTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaNestedLoop1xTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaNestedLoop2Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaNestedLoop2Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Two loops nested in an outer loop.
        rt::object!(t = LoopFinderTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        rt::local!(w1 = While::construct(t, (*t).p0));
        rt::local!(w2 = While::construct(t, (*t).p0));
        rt::local!(w3 = While::construct(t, (*t).p0));
        While::nest(w2, w1);
        While::nest(w3, w1);
        While::chain(w3, (*w2).exit);
        LoopFinderTester::return_(t, (*t).p0, (*t).start, (*w1).exit);
        let mut chain1: [*mut Node; 2] = [(*w1).loop_, (*w2).loop_];
        LoopFinderTester::check_nested_loops(t, &raw mut chain1 as *mut *mut Node, 2);
        let mut chain2: [*mut Node; 2] = [(*w1).loop_, (*w3).loop_];
        LoopFinderTester::check_nested_loops(t, &raw mut chain2 as *mut *mut Node, 2);
        let mut h1: [*mut Node; 1] = [(*w1).loop_];
        let mut b1: [*mut Node; 10] = [
            (*w1).branch,
            (*w1).if_true,
            (*w2).loop_,
            (*w2).branch,
            (*w2).if_true,
            (*w2).exit,
            (*w3).loop_,
            (*w3).branch,
            (*w3).if_true,
            (*w3).exit,
        ];
        LoopFinderTester::check_loop(t, &raw mut h1 as *mut *mut Node, 1, &raw mut b1 as *mut *mut Node, 10);
        let mut h2: [*mut Node; 1] = [(*w2).loop_];
        let mut b2: [*mut Node; 2] = [(*w2).branch, (*w2).if_true];
        LoopFinderTester::check_loop(t, &raw mut h2 as *mut *mut Node, 1, &raw mut b2 as *mut *mut Node, 2);
        let mut h3: [*mut Node; 1] = [(*w3).loop_];
        let mut b3: [*mut Node; 2] = [(*w3).branch, (*w3).if_true];
        LoopFinderTester::check_loop(t, &raw mut h3 as *mut *mut Node, 1, &raw mut b3 as *mut *mut Node, 2);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_NESTED_LOOP2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_nested_loop2_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_NESTED_LOOP2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaNestedLoop2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaNestedLoop2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    753,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                753,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                753,
            ),
            UniquePtrLoopAnalysisTestLaNestedLoop2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaNestedLoop2Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaNestedLoop2Test>::new_loop_analysis_test_la_nested_loop2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaNestedLoop2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_NESTED_LOOP2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaNestedLoop2TestVtable {
        destroy: LoopAnalysisTestLaNestedLoop2Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaNestedLoop2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaNestedLoop2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaNestedLoop3Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaNestedLoop3Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Three nested loops.
        rt::object!(t = LoopFinderTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        rt::local!(w1 = While::construct(t, (*t).p0));
        rt::local!(w2 = While::construct(t, (*t).p0));
        rt::local!(w3 = While::construct(t, (*t).p0));
        Node::replace_input((*w2).loop_, 0, (*w1).if_true);
        Node::replace_input((*w3).loop_, 0, (*w2).if_true);
        Node::replace_input((*w2).loop_, 1, (*w3).exit);
        Node::replace_input((*w1).loop_, 1, (*w2).exit);
        LoopFinderTester::return_(t, (*t).p0, (*t).start, (*w1).exit);
        let mut chain: [*mut Node; 3] = [(*w1).loop_, (*w2).loop_, (*w3).loop_];
        LoopFinderTester::check_nested_loops(t, &raw mut chain as *mut *mut Node, 3);
        let mut h1: [*mut Node; 1] = [(*w1).loop_];
        let mut b1: [*mut Node; 10] = [
            (*w1).branch,
            (*w1).if_true,
            (*w2).loop_,
            (*w2).branch,
            (*w2).if_true,
            (*w2).exit,
            (*w3).loop_,
            (*w3).branch,
            (*w3).if_true,
            (*w3).exit,
        ];
        LoopFinderTester::check_loop(t, &raw mut h1 as *mut *mut Node, 1, &raw mut b1 as *mut *mut Node, 10);
        let mut h2: [*mut Node; 1] = [(*w2).loop_];
        let mut b2: [*mut Node; 6] =
            [(*w2).branch, (*w2).if_true, (*w3).loop_, (*w3).branch, (*w3).if_true, (*w3).exit];
        LoopFinderTester::check_loop(t, &raw mut h2 as *mut *mut Node, 1, &raw mut b2 as *mut *mut Node, 6);
        let mut h3: [*mut Node; 1] = [(*w3).loop_];
        let mut b3: [*mut Node; 2] = [(*w3).branch, (*w3).if_true];
        LoopFinderTester::check_loop(t, &raw mut h3 as *mut *mut Node, 1, &raw mut b3 as *mut *mut Node, 2);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_NESTED_LOOP3_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_nested_loop3_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_NESTED_LOOP3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaNestedLoop3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaNestedLoop3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    784,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                784,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                784,
            ),
            UniquePtrLoopAnalysisTestLaNestedLoop3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaNestedLoop3Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaNestedLoop3Test>::new_loop_analysis_test_la_nested_loop3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaNestedLoop3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_NESTED_LOOP3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaNestedLoop3TestVtable {
        destroy: LoopAnalysisTestLaNestedLoop3Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaNestedLoop3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaNestedLoop3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaNestedLoop3cTest {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaNestedLoop3cTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Three nested loops with counters.
        rt::object!(t = LoopFinderTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        rt::local!(w1 = While::construct(t, (*t).p0));
        let c1 = Counter::new(w1, 0, 1);
        rt::local!(w2 = While::construct(t, (*t).p0));
        let c2 = Counter::new(w2, 0, 1);
        rt::local!(w3 = While::construct(t, (*t).p0));
        let c3 = Counter::new(w3, 0, 1);
        Node::replace_input((*w2).loop_, 0, (*w1).if_true);
        Node::replace_input((*w3).loop_, 0, (*w2).if_true);
        Node::replace_input((*w2).loop_, 1, (*w3).exit);
        Node::replace_input((*w1).loop_, 1, (*w2).exit);
        Node::replace_input((*w1).branch, 0, c1.phi);
        Node::replace_input((*w2).branch, 0, c2.phi);
        Node::replace_input((*w3).branch, 0, c3.phi);
        LoopFinderTester::return_(t, c1.phi, (*t).start, (*w1).exit);
        let mut chain: [*mut Node; 3] = [(*w1).loop_, (*w2).loop_, (*w3).loop_];
        LoopFinderTester::check_nested_loops(t, &raw mut chain as *mut *mut Node, 3);
        let mut h1: [*mut Node; 2] = [(*w1).loop_, c1.phi];
        let mut b1: [*mut Node; 15] = [
            (*w1).branch,
            (*w1).if_true,
            c1.add,
            c2.add,
            c2.add,
            c2.phi,
            c3.phi,
            (*w2).loop_,
            (*w2).branch,
            (*w2).if_true,
            (*w2).exit,
            (*w3).loop_,
            (*w3).branch,
            (*w3).if_true,
            (*w3).exit,
        ];
        LoopFinderTester::check_loop(t, &raw mut h1 as *mut *mut Node, 2, &raw mut b1 as *mut *mut Node, 15);
        let mut h2: [*mut Node; 2] = [(*w2).loop_, c2.phi];
        let mut b2: [*mut Node; 9] =
            [(*w2).branch, (*w2).if_true, c2.add, c3.add, c3.phi, (*w3).loop_, (*w3).branch, (*w3).if_true, (*w3).exit];
        LoopFinderTester::check_loop(t, &raw mut h2 as *mut *mut Node, 2, &raw mut b2 as *mut *mut Node, 9);
        let mut h3: [*mut Node; 2] = [(*w3).loop_, c3.phi];
        let mut b3: [*mut Node; 3] = [(*w3).branch, (*w3).if_true, c3.add];
        LoopFinderTester::check_loop(t, &raw mut h3 as *mut *mut Node, 2, &raw mut b3 as *mut *mut Node, 3);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_NESTED_LOOP3C_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_nested_loop3c_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_NESTED_LOOP3C_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaNestedLoop3cTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaNestedLoop3c".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    813,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                813,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                813,
            ),
            UniquePtrLoopAnalysisTestLaNestedLoop3cTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaNestedLoop3cTest>>(TestFactoryImplVtable::<LoopAnalysisTestLaNestedLoop3cTest>::new_loop_analysis_test_la_nested_loop3c_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaNestedLoop3cTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_NESTED_LOOP3C_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaNestedLoop3cTestVtable {
        destroy: LoopAnalysisTestLaNestedLoop3cTest::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaNestedLoop3cTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaNestedLoop3cTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaMultipleExit1Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaMultipleExit1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let max_exits: i32 = 10;
        rt::local!(merge, [*mut Node; 11]);
        rt::local!(body, [*mut Node; 20]);
        // A single loop with {i} exits.
        for i in 1..max_exits {
            rt::object!(t = LoopFinderTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
            let cond = (*t).p0;
            let mut merge_count: i32 = 0;
            let mut body_count: i32 = 0;
            let loop_ = TFGraph::new_node_node_operator_node(
                &raw mut (*t).graph,
                CommonOperatorBuilder::loop_(&raw mut (*t).common, 2, &FeedbackSource::new()),
                (*t).start,
                (*t).start,
            );
            let mut last = loop_;
            for _ in 0..i {
                let branch = TFGraph::new_node_node_operator_node(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::branch(&raw mut (*t).common, BranchHint::None, BranchSemantics::Unspecified),
                    cond,
                    last,
                );
                let if_true = TFGraph::new_node_operator_node(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::if_true(&raw mut (*t).common),
                    branch,
                );
                let exit = TFGraph::new_node_operator_node(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::if_false(&raw mut (*t).common),
                    branch,
                );
                last = if_true;
                let v = body_count;
                body_count = v.wrapping_add(1);
                *(body as *mut *mut Node).offset(v as isize) = branch;
                let v_2 = body_count;
                body_count = v_2.wrapping_add(1);
                *(body as *mut *mut Node).offset(v_2 as isize) = if_true;
                let v_3 = merge_count;
                merge_count = v_3.wrapping_add(1);
                *(merge as *mut *mut Node).offset(v_3 as isize) = exit;
            }
            Node::replace_input(loop_, 1, last); // form loop backedge.
            let end = TFGraph::new_node_with_input_count(
                &raw mut (*t).graph,
                CommonOperatorBuilder::merge(&raw mut (*t).common, i),
                i,
                merge as *const *mut Node,
                false,
            ); // form exit.
            TFGraph::set_end(&raw mut (*t).graph, end);
            let mut h: [*mut Node; 1] = [loop_];
            LoopFinderTester::check_loop(t, &raw mut h as *mut *mut Node, 1, body as *mut *mut Node, body_count);
        }
    }
}

pub static LOOP_ANALYSIS_TEST_LA_MULTIPLE_EXIT1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_multiple_exit1_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MULTIPLE_EXIT1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaMultipleExit1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaMultipleExit1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    850,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                850,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                850,
            ),
            UniquePtrLoopAnalysisTestLaMultipleExit1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaMultipleExit1Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaMultipleExit1Test>::new_loop_analysis_test_la_multiple_exit1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaMultipleExit1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_MULTIPLE_EXIT1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaMultipleExit1TestVtable {
        destroy: LoopAnalysisTestLaMultipleExit1Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaMultipleExit1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaMultipleExit1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaMultipleBackedge1Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaMultipleBackedge1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let max_backedges: i32 = 10;
        rt::local!(loop_inputs, [*mut Node; 11]);
        rt::local!(body, [*mut Node; 30]);
        // A single loop with {i} backedges.
        for i in 1..max_backedges {
            rt::object!(t = LoopFinderTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
            let mut j: i32 = 0;
            while j <= i {
                *(loop_inputs as *mut *mut Node).offset(j as isize) = (*t).start;
                j += 1;
            }
            let loop_ = TFGraph::new_node_with_input_count(
                &raw mut (*t).graph,
                CommonOperatorBuilder::loop_(&raw mut (*t).common, 1 + i, &FeedbackSource::new()),
                1 + i,
                loop_inputs as *const *mut Node,
                false,
            );
            let cond = (*t).p0;
            let mut body_count: i32 = 0;
            let mut exit = loop_;
            for b in 0..i {
                let branch = TFGraph::new_node_node_operator_node(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::branch(&raw mut (*t).common, BranchHint::None, BranchSemantics::Unspecified),
                    cond,
                    exit,
                );
                let if_true = TFGraph::new_node_operator_node(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::if_true(&raw mut (*t).common),
                    branch,
                );
                let if_false = TFGraph::new_node_operator_node(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::if_false(&raw mut (*t).common),
                    branch,
                );
                exit = if_false;
                let v = body_count;
                body_count = v.wrapping_add(1);
                *(body as *mut *mut Node).offset(v as isize) = branch;
                let v_2 = body_count;
                body_count = v_2.wrapping_add(1);
                *(body as *mut *mut Node).offset(v_2 as isize) = if_true;
                if b != i - 1 {
                    let v_3 = body_count;
                    body_count = v_3.wrapping_add(1);
                    *(body as *mut *mut Node).offset(v_3 as isize) = if_false;
                }
                Node::replace_input(loop_, 1 + b, if_true);
            }
            TFGraph::set_end(&raw mut (*t).graph, exit);
            let mut h: [*mut Node; 1] = [loop_];
            LoopFinderTester::check_loop(t, &raw mut h as *mut *mut Node, 1, body as *mut *mut Node, body_count);
        }
    }
}

pub static LOOP_ANALYSIS_TEST_LA_MULTIPLE_BACKEDGE1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_multiple_backedge1_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MULTIPLE_BACKEDGE1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaMultipleBackedge1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaMultipleBackedge1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    885,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                885,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                885,
            ),
            UniquePtrLoopAnalysisTestLaMultipleBackedge1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaMultipleBackedge1Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaMultipleBackedge1Test>::new_loop_analysis_test_la_multiple_backedge1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaMultipleBackedge1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_MULTIPLE_BACKEDGE1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaMultipleBackedge1TestVtable {
        destroy: LoopAnalysisTestLaMultipleBackedge1Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaMultipleBackedge1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaMultipleBackedge1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaEdgeMatrix1Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaEdgeMatrix1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test various kinds of extra edges added to a simple loop.
        for i in 0..3i32 {
            for j in 0..3i32 {
                for k in 0..3i32 {
                    rt::object!(
                        t = LoopFinderTester::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
                        )
                    );
                    let p1 = MachineGraph::int32_constant(&raw mut (*t).jsgraph.base, 11);
                    let p2 = MachineGraph::int32_constant(&raw mut (*t).jsgraph.base, 22);
                    let p3 = MachineGraph::int32_constant(&raw mut (*t).jsgraph.base, 33);
                    let loop_ = TFGraph::new_node_node_operator_node(
                        &raw mut (*t).graph,
                        CommonOperatorBuilder::loop_(&raw mut (*t).common, 2, &FeedbackSource::new()),
                        (*t).start,
                        (*t).start,
                    );
                    let phi = TFGraph::new_node_node_node_operator_3(
                        &raw mut (*t).graph,
                        CommonOperatorBuilder::phi(&raw mut (*t).common, MachineRepresentation::Word32, 2),
                        (*t).one,
                        p1,
                        loop_,
                    );
                    let cond = TFGraph::new_node_node_operator_node(&raw mut (*t).graph, INT_ADD.p(), phi, p2);
                    let branch = TFGraph::new_node_node_operator_node(
                        &raw mut (*t).graph,
                        CommonOperatorBuilder::branch(
                            &raw mut (*t).common,
                            BranchHint::None,
                            BranchSemantics::Unspecified,
                        ),
                        cond,
                        loop_,
                    );
                    let if_true = TFGraph::new_node_operator_node(
                        &raw mut (*t).graph,
                        CommonOperatorBuilder::if_true(&raw mut (*t).common),
                        branch,
                    );
                    let exit = TFGraph::new_node_operator_node(
                        &raw mut (*t).graph,
                        CommonOperatorBuilder::if_false(&raw mut (*t).common),
                        branch,
                    );
                    Node::replace_input(loop_, 1, if_true);
                    let zero = TFGraph::new_node_2(
                        &raw mut (*t).graph,
                        CommonOperatorBuilder::int32_constant(&raw mut (*t).common, 0),
                    );
                    let ret_ = TFGraph::new_node_node_node_node_16(
                        &raw mut (*t).graph,
                        CommonOperatorBuilder::return_(&raw mut (*t).common, 1),
                        zero,
                        p3,
                        (*t).start,
                        exit,
                    );
                    TFGraph::set_end(&raw mut (*t).graph, ret_);
                    let mut choices: [*mut Node; 3] = [p1, phi, cond];
                    Node::replace_uses(p1, *(&raw mut choices as *mut *mut Node).offset(i as isize));
                    Node::replace_uses(p2, *(&raw mut choices as *mut *mut Node).offset(j as isize));
                    Node::replace_uses(p3, *(&raw mut choices as *mut *mut Node).offset(k as isize));
                    let mut header: [*mut Node; 2] = [loop_, phi];
                    let mut body: [*mut Node; 3] = [cond, branch, if_true];
                    LoopFinderTester::check_loop(
                        t,
                        &raw mut header as *mut *mut Node,
                        2,
                        &raw mut body as *mut *mut Node,
                        3,
                    );
                }
            }
        }
    }
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_edge_matrix1_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaEdgeMatrix1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaEdgeMatrix1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    921,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                921,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                921,
            ),
            UniquePtrLoopAnalysisTestLaEdgeMatrix1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaEdgeMatrix1Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaEdgeMatrix1Test>::new_loop_analysis_test_la_edge_matrix1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaEdgeMatrix1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaEdgeMatrix1TestVtable {
        destroy: LoopAnalysisTestLaEdgeMatrix1Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaEdgeMatrix1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaEdgeMatrix1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaEdgeMatrix2_0Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaEdgeMatrix2_0Test {
    pub unsafe fn test_body(this: *mut Self) { LoopAnalysisTest::run_edge_matrix2(this as *mut LoopAnalysisTest, 0); }
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_0_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_edge_matrix2_0_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_0_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaEdgeMatrix2_0Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaEdgeMatrix2_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    957,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                957,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                957,
            ),
            UniquePtrLoopAnalysisTestLaEdgeMatrix2_0Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaEdgeMatrix2_0Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaEdgeMatrix2_0Test>::new_loop_analysis_test_la_edge_matrix2_0_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaEdgeMatrix2_0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_0_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaEdgeMatrix2_0TestVtable {
        destroy: LoopAnalysisTestLaEdgeMatrix2_0Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaEdgeMatrix2_0Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaEdgeMatrix2_0Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaEdgeMatrix2_1Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaEdgeMatrix2_1Test {
    pub unsafe fn test_body(this: *mut Self) { LoopAnalysisTest::run_edge_matrix2(this as *mut LoopAnalysisTest, 1); }
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_edge_matrix2_1_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaEdgeMatrix2_1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaEdgeMatrix2_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    959,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                959,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                959,
            ),
            UniquePtrLoopAnalysisTestLaEdgeMatrix2_1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaEdgeMatrix2_1Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaEdgeMatrix2_1Test>::new_loop_analysis_test_la_edge_matrix2_1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaEdgeMatrix2_1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaEdgeMatrix2_1TestVtable {
        destroy: LoopAnalysisTestLaEdgeMatrix2_1Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaEdgeMatrix2_1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaEdgeMatrix2_1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaEdgeMatrix2_2Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaEdgeMatrix2_2Test {
    pub unsafe fn test_body(this: *mut Self) { LoopAnalysisTest::run_edge_matrix2(this as *mut LoopAnalysisTest, 2); }
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_edge_matrix2_2_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaEdgeMatrix2_2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaEdgeMatrix2_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    961,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                961,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                961,
            ),
            UniquePtrLoopAnalysisTestLaEdgeMatrix2_2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaEdgeMatrix2_2Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaEdgeMatrix2_2Test>::new_loop_analysis_test_la_edge_matrix2_2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaEdgeMatrix2_2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaEdgeMatrix2_2TestVtable {
        destroy: LoopAnalysisTestLaEdgeMatrix2_2Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaEdgeMatrix2_2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaEdgeMatrix2_2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaEdgeMatrix2_3Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaEdgeMatrix2_3Test {
    pub unsafe fn test_body(this: *mut Self) { LoopAnalysisTest::run_edge_matrix2(this as *mut LoopAnalysisTest, 3); }
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_3_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_edge_matrix2_3_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaEdgeMatrix2_3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaEdgeMatrix2_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    963,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                963,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                963,
            ),
            UniquePtrLoopAnalysisTestLaEdgeMatrix2_3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaEdgeMatrix2_3Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaEdgeMatrix2_3Test>::new_loop_analysis_test_la_edge_matrix2_3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaEdgeMatrix2_3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaEdgeMatrix2_3TestVtable {
        destroy: LoopAnalysisTestLaEdgeMatrix2_3Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaEdgeMatrix2_3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaEdgeMatrix2_3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaEdgeMatrix2_4Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaEdgeMatrix2_4Test {
    pub unsafe fn test_body(this: *mut Self) { LoopAnalysisTest::run_edge_matrix2(this as *mut LoopAnalysisTest, 4); }
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_4_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_edge_matrix2_4_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_4_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaEdgeMatrix2_4Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaEdgeMatrix2_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    965,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                965,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                965,
            ),
            UniquePtrLoopAnalysisTestLaEdgeMatrix2_4Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaEdgeMatrix2_4Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaEdgeMatrix2_4Test>::new_loop_analysis_test_la_edge_matrix2_4_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaEdgeMatrix2_4Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX2_4_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaEdgeMatrix2_4TestVtable {
        destroy: LoopAnalysisTestLaEdgeMatrix2_4Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaEdgeMatrix2_4Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaEdgeMatrix2_4Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test all possible legal triply-nested loops with conditions and phis.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaEdgeMatrix3_0Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaEdgeMatrix3_0Test {
    pub unsafe fn test_body(this: *mut Self) { LoopAnalysisTest::run_edge_matrix3_i(this as *mut LoopAnalysisTest, 0); }
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_0_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_edge_matrix3_0_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_0_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaEdgeMatrix3_0Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaEdgeMatrix3_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    968,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                968,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                968,
            ),
            UniquePtrLoopAnalysisTestLaEdgeMatrix3_0Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaEdgeMatrix3_0Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaEdgeMatrix3_0Test>::new_loop_analysis_test_la_edge_matrix3_0_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaEdgeMatrix3_0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_0_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test all possible legal triply-nested loops with conditions and phis.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaEdgeMatrix3_0TestVtable {
        destroy: LoopAnalysisTestLaEdgeMatrix3_0Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaEdgeMatrix3_0Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaEdgeMatrix3_0Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaEdgeMatrix3_1Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaEdgeMatrix3_1Test {
    pub unsafe fn test_body(this: *mut Self) { LoopAnalysisTest::run_edge_matrix3_i(this as *mut LoopAnalysisTest, 1); }
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_edge_matrix3_1_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaEdgeMatrix3_1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaEdgeMatrix3_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    970,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                970,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                970,
            ),
            UniquePtrLoopAnalysisTestLaEdgeMatrix3_1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaEdgeMatrix3_1Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaEdgeMatrix3_1Test>::new_loop_analysis_test_la_edge_matrix3_1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaEdgeMatrix3_1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaEdgeMatrix3_1TestVtable {
        destroy: LoopAnalysisTestLaEdgeMatrix3_1Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaEdgeMatrix3_1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaEdgeMatrix3_1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaEdgeMatrix3_2Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaEdgeMatrix3_2Test {
    pub unsafe fn test_body(this: *mut Self) { LoopAnalysisTest::run_edge_matrix3_i(this as *mut LoopAnalysisTest, 2); }
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_edge_matrix3_2_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaEdgeMatrix3_2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaEdgeMatrix3_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    972,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                972,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                972,
            ),
            UniquePtrLoopAnalysisTestLaEdgeMatrix3_2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaEdgeMatrix3_2Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaEdgeMatrix3_2Test>::new_loop_analysis_test_la_edge_matrix3_2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaEdgeMatrix3_2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaEdgeMatrix3_2TestVtable {
        destroy: LoopAnalysisTestLaEdgeMatrix3_2Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaEdgeMatrix3_2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaEdgeMatrix3_2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaEdgeMatrix3_3Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaEdgeMatrix3_3Test {
    pub unsafe fn test_body(this: *mut Self) { LoopAnalysisTest::run_edge_matrix3_i(this as *mut LoopAnalysisTest, 3); }
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_3_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_edge_matrix3_3_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaEdgeMatrix3_3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaEdgeMatrix3_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    974,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                974,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                974,
            ),
            UniquePtrLoopAnalysisTestLaEdgeMatrix3_3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaEdgeMatrix3_3Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaEdgeMatrix3_3Test>::new_loop_analysis_test_la_edge_matrix3_3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaEdgeMatrix3_3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaEdgeMatrix3_3TestVtable {
        destroy: LoopAnalysisTestLaEdgeMatrix3_3Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaEdgeMatrix3_3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaEdgeMatrix3_3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaEdgeMatrix3_4Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaEdgeMatrix3_4Test {
    pub unsafe fn test_body(this: *mut Self) { LoopAnalysisTest::run_edge_matrix3_i(this as *mut LoopAnalysisTest, 4); }
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_4_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_edge_matrix3_4_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_4_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaEdgeMatrix3_4Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaEdgeMatrix3_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    976,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                976,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                976,
            ),
            UniquePtrLoopAnalysisTestLaEdgeMatrix3_4Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaEdgeMatrix3_4Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaEdgeMatrix3_4Test>::new_loop_analysis_test_la_edge_matrix3_4_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaEdgeMatrix3_4Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_4_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaEdgeMatrix3_4TestVtable {
        destroy: LoopAnalysisTestLaEdgeMatrix3_4Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaEdgeMatrix3_4Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaEdgeMatrix3_4Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaEdgeMatrix3_5Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaEdgeMatrix3_5Test {
    pub unsafe fn test_body(this: *mut Self) { LoopAnalysisTest::run_edge_matrix3_i(this as *mut LoopAnalysisTest, 5); }
}

pub static LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_5_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_edge_matrix3_5_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_5_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaEdgeMatrix3_5Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaEdgeMatrix3_5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    978,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                978,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                978,
            ),
            UniquePtrLoopAnalysisTestLaEdgeMatrix3_5Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaEdgeMatrix3_5Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaEdgeMatrix3_5Test>::new_loop_analysis_test_la_edge_matrix3_5_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaEdgeMatrix3_5Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_EDGE_MATRIX3_5_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaEdgeMatrix3_5TestVtable {
        destroy: LoopAnalysisTestLaEdgeMatrix3_5Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaEdgeMatrix3_5Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaEdgeMatrix3_5Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyChained30Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaManyChained30Test {
    pub unsafe fn test_body(this: *mut Self) {
        LoopAnalysisTest::run_many_chained_loops_i(this as *mut LoopAnalysisTest, 30);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_30_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_chained_30_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_30_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaManyChained30Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaManyChained_30".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    980,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                980,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                980,
            ),
            UniquePtrLoopAnalysisTestLaManyChained30Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaManyChained30Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaManyChained30Test>::new_loop_analysis_test_la_many_chained_30_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaManyChained30Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_MANY_CHAINED30_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaManyChained30TestVtable {
        destroy: LoopAnalysisTestLaManyChained30Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaManyChained30Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaManyChained30Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyChained31Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaManyChained31Test {
    pub unsafe fn test_body(this: *mut Self) {
        LoopAnalysisTest::run_many_chained_loops_i(this as *mut LoopAnalysisTest, 31);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_31_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_chained_31_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_31_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaManyChained31Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaManyChained_31".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    981,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                981,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                981,
            ),
            UniquePtrLoopAnalysisTestLaManyChained31Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaManyChained31Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaManyChained31Test>::new_loop_analysis_test_la_many_chained_31_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaManyChained31Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_MANY_CHAINED31_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaManyChained31TestVtable {
        destroy: LoopAnalysisTestLaManyChained31Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaManyChained31Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaManyChained31Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyChained32Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaManyChained32Test {
    pub unsafe fn test_body(this: *mut Self) {
        LoopAnalysisTest::run_many_chained_loops_i(this as *mut LoopAnalysisTest, 32);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_chained_32_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaManyChained32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaManyChained_32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    982,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                982,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                982,
            ),
            UniquePtrLoopAnalysisTestLaManyChained32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaManyChained32Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaManyChained32Test>::new_loop_analysis_test_la_many_chained_32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaManyChained32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_MANY_CHAINED32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaManyChained32TestVtable {
        destroy: LoopAnalysisTestLaManyChained32Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaManyChained32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaManyChained32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyChained33Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaManyChained33Test {
    pub unsafe fn test_body(this: *mut Self) {
        LoopAnalysisTest::run_many_chained_loops_i(this as *mut LoopAnalysisTest, 33);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_33_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_chained_33_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_33_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaManyChained33Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaManyChained_33".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    983,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                983,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                983,
            ),
            UniquePtrLoopAnalysisTestLaManyChained33Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaManyChained33Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaManyChained33Test>::new_loop_analysis_test_la_many_chained_33_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaManyChained33Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_MANY_CHAINED33_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaManyChained33TestVtable {
        destroy: LoopAnalysisTestLaManyChained33Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaManyChained33Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaManyChained33Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyChained34Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaManyChained34Test {
    pub unsafe fn test_body(this: *mut Self) {
        LoopAnalysisTest::run_many_chained_loops_i(this as *mut LoopAnalysisTest, 34);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_34_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_chained_34_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_34_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaManyChained34Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaManyChained_34".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    984,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                984,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                984,
            ),
            UniquePtrLoopAnalysisTestLaManyChained34Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaManyChained34Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaManyChained34Test>::new_loop_analysis_test_la_many_chained_34_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaManyChained34Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_MANY_CHAINED34_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaManyChained34TestVtable {
        destroy: LoopAnalysisTestLaManyChained34Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaManyChained34Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaManyChained34Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyChained62Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaManyChained62Test {
    pub unsafe fn test_body(this: *mut Self) {
        LoopAnalysisTest::run_many_chained_loops_i(this as *mut LoopAnalysisTest, 62);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_62_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_chained_62_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_62_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaManyChained62Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaManyChained_62".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    985,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                985,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                985,
            ),
            UniquePtrLoopAnalysisTestLaManyChained62Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaManyChained62Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaManyChained62Test>::new_loop_analysis_test_la_many_chained_62_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaManyChained62Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_MANY_CHAINED62_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaManyChained62TestVtable {
        destroy: LoopAnalysisTestLaManyChained62Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaManyChained62Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaManyChained62Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyChained63Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaManyChained63Test {
    pub unsafe fn test_body(this: *mut Self) {
        LoopAnalysisTest::run_many_chained_loops_i(this as *mut LoopAnalysisTest, 63);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_63_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_chained_63_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_63_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaManyChained63Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaManyChained_63".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    986,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                986,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                986,
            ),
            UniquePtrLoopAnalysisTestLaManyChained63Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaManyChained63Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaManyChained63Test>::new_loop_analysis_test_la_many_chained_63_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaManyChained63Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_MANY_CHAINED63_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaManyChained63TestVtable {
        destroy: LoopAnalysisTestLaManyChained63Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaManyChained63Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaManyChained63Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyChained64Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaManyChained64Test {
    pub unsafe fn test_body(this: *mut Self) {
        LoopAnalysisTest::run_many_chained_loops_i(this as *mut LoopAnalysisTest, 64);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_chained_64_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_CHAINED_64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaManyChained64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaManyChained_64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    987,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                987,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                987,
            ),
            UniquePtrLoopAnalysisTestLaManyChained64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaManyChained64Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaManyChained64Test>::new_loop_analysis_test_la_many_chained_64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaManyChained64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_MANY_CHAINED64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaManyChained64TestVtable {
        destroy: LoopAnalysisTestLaManyChained64Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaManyChained64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaManyChained64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyNested30Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaManyNested30Test {
    pub unsafe fn test_body(this: *mut Self) {
        LoopAnalysisTest::run_many_nested_loops_i(this as *mut LoopAnalysisTest, 30);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_NESTED_30_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_nested_30_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_NESTED_30_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaManyNested30Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaManyNested_30".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    989,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                989,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                989,
            ),
            UniquePtrLoopAnalysisTestLaManyNested30Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaManyNested30Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaManyNested30Test>::new_loop_analysis_test_la_many_nested_30_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaManyNested30Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_MANY_NESTED30_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaManyNested30TestVtable {
        destroy: LoopAnalysisTestLaManyNested30Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaManyNested30Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaManyNested30Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyNested31Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaManyNested31Test {
    pub unsafe fn test_body(this: *mut Self) {
        LoopAnalysisTest::run_many_nested_loops_i(this as *mut LoopAnalysisTest, 31);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_NESTED_31_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_nested_31_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_NESTED_31_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaManyNested31Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaManyNested_31".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    990,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                990,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                990,
            ),
            UniquePtrLoopAnalysisTestLaManyNested31Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaManyNested31Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaManyNested31Test>::new_loop_analysis_test_la_many_nested_31_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaManyNested31Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_MANY_NESTED31_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaManyNested31TestVtable {
        destroy: LoopAnalysisTestLaManyNested31Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaManyNested31Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaManyNested31Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyNested32Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaManyNested32Test {
    pub unsafe fn test_body(this: *mut Self) {
        LoopAnalysisTest::run_many_nested_loops_i(this as *mut LoopAnalysisTest, 32);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_NESTED_32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_nested_32_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_NESTED_32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaManyNested32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaManyNested_32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    991,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                991,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                991,
            ),
            UniquePtrLoopAnalysisTestLaManyNested32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaManyNested32Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaManyNested32Test>::new_loop_analysis_test_la_many_nested_32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaManyNested32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_MANY_NESTED32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaManyNested32TestVtable {
        destroy: LoopAnalysisTestLaManyNested32Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaManyNested32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaManyNested32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyNested33Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaManyNested33Test {
    pub unsafe fn test_body(this: *mut Self) {
        LoopAnalysisTest::run_many_nested_loops_i(this as *mut LoopAnalysisTest, 33);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_NESTED_33_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_nested_33_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_NESTED_33_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaManyNested33Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaManyNested_33".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    992,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                992,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                992,
            ),
            UniquePtrLoopAnalysisTestLaManyNested33Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaManyNested33Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaManyNested33Test>::new_loop_analysis_test_la_many_nested_33_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaManyNested33Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_MANY_NESTED33_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaManyNested33TestVtable {
        destroy: LoopAnalysisTestLaManyNested33Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaManyNested33Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaManyNested33Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyNested34Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaManyNested34Test {
    pub unsafe fn test_body(this: *mut Self) {
        LoopAnalysisTest::run_many_nested_loops_i(this as *mut LoopAnalysisTest, 34);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_NESTED_34_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_nested_34_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_NESTED_34_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaManyNested34Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaManyNested_34".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    993,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                993,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                993,
            ),
            UniquePtrLoopAnalysisTestLaManyNested34Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaManyNested34Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaManyNested34Test>::new_loop_analysis_test_la_many_nested_34_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaManyNested34Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_MANY_NESTED34_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaManyNested34TestVtable {
        destroy: LoopAnalysisTestLaManyNested34Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaManyNested34Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaManyNested34Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyNested62Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaManyNested62Test {
    pub unsafe fn test_body(this: *mut Self) {
        LoopAnalysisTest::run_many_nested_loops_i(this as *mut LoopAnalysisTest, 62);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_NESTED_62_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_nested_62_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_NESTED_62_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaManyNested62Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaManyNested_62".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    994,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                994,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                994,
            ),
            UniquePtrLoopAnalysisTestLaManyNested62Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaManyNested62Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaManyNested62Test>::new_loop_analysis_test_la_many_nested_62_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaManyNested62Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_MANY_NESTED62_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaManyNested62TestVtable {
        destroy: LoopAnalysisTestLaManyNested62Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaManyNested62Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaManyNested62Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyNested63Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaManyNested63Test {
    pub unsafe fn test_body(this: *mut Self) {
        LoopAnalysisTest::run_many_nested_loops_i(this as *mut LoopAnalysisTest, 63);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_NESTED_63_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_nested_63_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_NESTED_63_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaManyNested63Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaManyNested_63".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    995,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                995,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                995,
            ),
            UniquePtrLoopAnalysisTestLaManyNested63Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaManyNested63Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaManyNested63Test>::new_loop_analysis_test_la_many_nested_63_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaManyNested63Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_MANY_NESTED63_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaManyNested63TestVtable {
        destroy: LoopAnalysisTestLaManyNested63Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaManyNested63Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaManyNested63Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaManyNested64Test {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaManyNested64Test {
    pub unsafe fn test_body(this: *mut Self) {
        LoopAnalysisTest::run_many_nested_loops_i(this as *mut LoopAnalysisTest, 64);
    }
}

pub static LOOP_ANALYSIS_TEST_LA_MANY_NESTED_64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_many_nested_64_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_MANY_NESTED_64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaManyNested64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaManyNested_64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    996,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                996,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                996,
            ),
            UniquePtrLoopAnalysisTestLaManyNested64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaManyNested64Test>>(TestFactoryImplVtable::<LoopAnalysisTestLaManyNested64Test>::new_loop_analysis_test_la_many_nested_64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaManyNested64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_MANY_NESTED64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaManyNested64TestVtable {
        destroy: LoopAnalysisTestLaManyNested64Test::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaManyNested64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaManyNested64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTestLaPhiTangleTest {
    pub base: LoopAnalysisTest,
}

impl LoopAnalysisTestLaPhiTangleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(t = LoopFinderTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
    }
}

pub static LOOP_ANALYSIS_TEST_LA_PHI_TANGLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_analysis_test_la_phi_tangle_test_test_info() {
    *LOOP_ANALYSIS_TEST_LA_PHI_TANGLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopAnalysisTestLaPhiTangleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LaPhiTangle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    998,
                );
                t_2.live()
            },
            get_type_id_loop_analysis_test(),
            SuiteApiResolver::<LoopAnalysisTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                998,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                998,
            ),
            UniquePtrLoopAnalysisTestLaPhiTangleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopAnalysisTestLaPhiTangleTest>>(
                    TestFactoryImplVtable::<LoopAnalysisTestLaPhiTangleTest>::new_loop_analysis_test_la_phi_tangle_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTestLaPhiTangleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopAnalysisTest::construct(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_ANALYSIS_TEST_LA_PHI_TANGLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopAnalysisTest::destroy(this as *mut LoopAnalysisTest); }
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
    type_info: std::ptr::null(),
    slots: LoopAnalysisTestLaPhiTangleTestVtable {
        destroy: LoopAnalysisTestLaPhiTangleTest::destroy,
        delete: |p0| unsafe {
            LoopAnalysisTestLaPhiTangleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopAnalysisTestLaPhiTangleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
