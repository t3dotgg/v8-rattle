// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/loop-analysis-unittest.cc

use crate::lib::__algorithm::find::__Cr_find_T_T_T_232_68ed5;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_0318_f0318, __Cr_unique_ptr_298b_6298b, __Cr_unique_ptr_546c_c4b974218753546c,
    __Cr_unique_ptr_6223_96223, __Cr_unique_ptr_f4ec_4f4ec, __Cr_unique_ptr_fe56_bfe56, make_unique_T_712,
    unique_ptr_0246, unique_ptr_0282, unique_ptr_02a1, unique_ptr_164b, unique_ptr_25aa, unique_ptr_29e3,
    unique_ptr_2d54, unique_ptr_3476, unique_ptr_34a2, unique_ptr_34ef, unique_ptr_56d5, unique_ptr_5fde,
    unique_ptr_6187, unique_ptr_6556, unique_ptr_7ca7, unique_ptr_87f2, unique_ptr_8c9a, unique_ptr_8e2d,
    unique_ptr_9114, unique_ptr_947f, unique_ptr_9bce, unique_ptr_a875, unique_ptr_b1d6, unique_ptr_b289,
    unique_ptr_b45f, unique_ptr_bfcc, unique_ptr_c594, unique_ptr_ce8f, unique_ptr_d23d, unique_ptr_d914,
    unique_ptr_d930, unique_ptr_dd24, unique_ptr_df3e, unique_ptr_ede1, unique_ptr_ef28, unique_ptr_efc9,
    unique_ptr_f08d, unique_ptr_f582, unique_ptr_fbbe,
};
use crate::lib::__ostream::basic_ostream::op_shl_StdoutStream_AsRPO_0;
use crate::lib::string::basic_string;
use crate::src::base::flags::Flags;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::{
    V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_a67a9, base_CmpNEImpl_T_T_425_71631,
};
use crate::src::codegen::machine_type::machine_representation;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::common::globals::branch_hint;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, branch_semantics};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::loop_analysis::{LoopFinder, LoopTree, LoopTree_Loop};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_graph_visualizer::AsRPO;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_LoopAnalysisTest;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithInternalIsolateMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub static kIntAdd: rt::Global<Operator> = rt::Global::zeroed();

pub unsafe fn start_kIntAdd() {
    Operator::ctor(
        kIntAdd.p(),
        IrOpcode::kInt32Add as u16,
        <Flags<u8>>::base_new_T_a7beb(Operator::kPure),
        c"Int32Add".as_ptr(),
        2,
        0,
        0,
        1,
        0,
        0,
    );
}

pub static kIntLt: rt::Global<Operator> = rt::Global::zeroed();

pub unsafe fn start_kIntLt() {
    Operator::ctor(
        kIntLt.p(),
        IrOpcode::kInt32LessThan as u16,
        <Flags<u8>>::base_new_T_a7beb(Operator::kPure),
        c"Int32LessThan".as_ptr(),
        2,
        0,
        0,
        1,
        0,
        0,
    );
}

pub static kStore: rt::Global<Operator> = rt::Global::zeroed();

pub unsafe fn start_kStore() {
    Operator::ctor(
        kStore.p(),
        IrOpcode::kStore as u16,
        <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
        c"Store".as_ptr(),
        1,
        1,
        1,
        0,
        1,
        0,
    );
}

pub const kNumLeafs: i32 = 4;

/// A helper for all tests dealing with LoopFinder.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopFinderTester {
    pub isolate: *mut Isolate,
    pub zone_: *mut Zone,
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
    pub leaf: [*mut Node; kNumLeafs as usize],
    pub loop_tree: *mut LoopTree,
}

impl rt::Destroy for LoopFinderTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoopFinderTester) { LoopFinderTester::dtor(this) }
}

impl LoopFinderTester {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSGraph::dtor(&raw mut (*this).jsgraph); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        (*this).isolate = isolate;
        (*this).zone_ = zone;
        (*this).tick_counter = TickCounter::new();
        CommonOperatorBuilder::ctor(&raw mut (*this).common, zone);
        TFGraph::ctor(&raw mut (*this).graph, zone);
        JSGraph::ctor(
            &raw mut (*this).jsgraph,
            isolate,
            &raw mut (*this).graph,
            &raw mut (*this).common,
            std::ptr::null_mut::<JSOperatorBuilder>(),
            std::ptr::null_mut::<SimplifiedOperatorBuilder>(),
            std::ptr::null_mut::<MachineOperatorBuilder>(),
        );
        (*this).start =
            TFGraph::NewNode(&raw mut (*this).graph, CommonOperatorBuilder::Start(&raw mut (*this).common, 1));
        (*this).end = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            &raw mut (*this).graph,
            CommonOperatorBuilder::End(&raw mut (*this).common, 1),
            (*this).start,
        );
        (*this).p0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            &raw mut (*this).graph,
            CommonOperatorBuilder::Parameter(&raw mut (*this).common, 0, std::ptr::null::<i8>()),
            (*this).start,
        );
        (*this).zero = MachineGraph::Int32Constant(&raw mut (*this).jsgraph.base, 0);
        (*this).one = JSGraph::OneConstant(&raw mut (*this).jsgraph).to_Node_ptr();
        (*this).half = JSGraph::ConstantNoHole(&raw mut (*this).jsgraph, 0.5);
        (*this).self_ = TFGraph::NewNode(
            &raw mut (*this).graph,
            CommonOperatorBuilder::Int32Constant(&raw mut (*this).common, -1430532899),
        );
        (*this).dead = TFGraph::NewNode(&raw mut (*this).graph, CommonOperatorBuilder::Dead(&raw mut (*this).common));
        (*this).loop_tree = std::ptr::null_mut::<LoopTree>();
        TFGraph::SetEnd(&raw mut (*this).graph, (*this).end);
        TFGraph::SetStart(&raw mut (*this).graph, (*this).start);
        (*this).leaf[0] = (*this).zero;
        (*this).leaf[1] = (*this).one;
        (*this).leaf[2] = (*this).half;
        (*this).leaf[3] = (*this).p0;
    }

    #[inline]
    pub unsafe fn op(this: *mut Self, count: i32, effect: bool) -> *const Operator {
        if effect {
            CommonOperatorBuilder::EffectPhi(&raw mut (*this).common, count)
        } else {
            CommonOperatorBuilder::Phi(&raw mut (*this).common, machine_representation::kTagged, count)
        }
    }

    #[inline]
    pub unsafe fn Return(this: *mut Self, val: *mut Node, effect: *mut Node, control: *mut Node) -> *mut Node {
        let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
            &raw mut (*this).graph,
            CommonOperatorBuilder::Return(&raw mut (*this).common, 1),
            (*this).zero,
            val,
            effect,
            control,
        );
        Node::ReplaceInput((*this).end, 0, ret_);
        ret_
    }

    #[inline]
    pub unsafe fn GetLoopTree(this: *mut Self) -> *mut LoopTree {
        if (*this).loop_tree.is_null() {
            if (*v8_flags.p()).trace_turbo_graph.to_bool() {
                {
                    rt::temp!(t_1, StdoutStream);
                    StdoutStream::ctor(t_1.p());
                    op_shl_StdoutStream_AsRPO_0(t_1.live(), &AsRPO::new(&raw const (*this).graph));
                }
            }
            rt::local!(zone, Zone);
            Zone::ctor(zone, Isolate::allocator((*this).isolate), c"GetLoopTree".as_ptr());
            let _zone = rt::guard(zone);
            (*this).loop_tree = LoopFinder::BuildLoopTree(&raw mut (*this).graph, &raw mut (*this).tick_counter, zone);
        }
        (*this).loop_tree
    }

    #[inline]
    pub unsafe fn CheckLoop(
        this: *mut Self,
        header: *mut *mut Node,
        header_count: i32,
        body: *mut *mut Node,
        body_count: i32,
    ) {
        let tree = Self::GetLoopTree(this);
        let loop_ = LoopTree::ContainingLoop(tree, *header.add(0));
        rt::check!(!loop_.is_null(), V8_Fatal, c"loop");
        rt::check!(
            header_count == LoopTree_Loop::HeaderSize(loop_) as i32,
            V8_Fatal,
            c"header_count == static_cast<int>(loop->HeaderSize())"
        );
        for i in 0..header_count {
            // Each header node should be in the loop.
            let _cmp = base_CmpEQImpl_T_T_424_a67a9::<LoopTree_Loop>(
                loop_,
                LoopTree::ContainingLoop(tree, *header.offset(i as isize)),
            );
            rt::check!(_cmp, V8_Fatal, c"loop == tree->ContainingLoop(header[i])");
            Self::CheckRangeContains(this, LoopTree::HeaderNodes(tree, loop_), *header.offset(i as isize));
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(body_count, LoopTree_Loop::BodySize(loop_) as i32);
        rt::check!(_cmp, V8_Fatal, c"body_count == static_cast<int>(loop->BodySize())");
        // TODO(turbofan): O(n^2) set equivalence in this test.
        for i in 0..body_count {
            // Each body node should be contained in the loop.
            rt::check!(
                LoopTree::Contains(tree, loop_, *body.offset(i as isize)),
                V8_Fatal,
                c"tree->Contains(loop, body[i])"
            );
            Self::CheckRangeContains(this, LoopTree::BodyNodes(tree, loop_), *body.offset(i as isize));
        }
    }

    #[inline]
    pub unsafe fn CheckRangeContains(this: *mut Self, range: iterator_range<*mut *mut Node>, node: *mut Node) {
        let _cmp = base_CmpNEImpl_T_T_425_71631::<*mut Node>(
            range.base_end_const_3780d(),
            __Cr_find_T_T_T_232_68ed5::<Node>(
                range.base_begin_const_9c209(),
                range.base_end_const_3780d(),
                &raw const node,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"range.end() != std::find(range.begin(), range.end(), node)");
    }

    #[inline]
    pub unsafe fn CheckNestedLoops(this: *mut Self, chain: *mut *mut Node, chain_count: i32) {
        let tree = Self::GetLoopTree(this);
        for i in 0..chain_count {
            let header = *chain.offset(i as isize);
            // Each header should be in a loop.
            let loop_ = LoopTree::ContainingLoop(tree, header);
            rt::check!(!loop_.is_null(), V8_Fatal, c"loop");
            // Check parentage.
            let parent: *mut LoopTree_Loop = if i == 0 {
                std::ptr::null_mut::<LoopTree_Loop>()
            } else {
                LoopTree::ContainingLoop(tree, *chain.offset((i - 1) as isize))
            };
            let _cmp = base_CmpEQImpl_T_T_424_a67a9::<LoopTree_Loop>(parent, LoopTree_Loop::parent(loop_));
            rt::check!(_cmp, V8_Fatal, c"parent == loop->parent()");
            let mut j = i - 1;
            while j >= 0 {
                // This loop should be nested inside all the outer loops.
                let outer_header = *chain.offset(j as isize);
                let outer = LoopTree::ContainingLoop(tree, outer_header);
                rt::check!(LoopTree::Contains(tree, outer, header), V8_Fatal, c"tree->Contains(outer, header)");
                rt::check!(
                    !LoopTree::Contains(tree, loop_, outer_header),
                    V8_Fatal,
                    c"!tree->Contains(loop, outer_header)"
                );
                j -= 1;
            }
        }
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone_ }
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
    pub unsafe fn ctor(this: *mut Self, R: *mut LoopFinderTester, cond: *mut Node) {
        (*this).t = R;
        (*this).loop_ = TFGraph::NewNode_Node_ptr_Node_ptr(
            &raw mut (*(*this).t).graph,
            CommonOperatorBuilder::Loop(&raw mut (*(*this).t).common, 2, &FeedbackSource::new()),
            (*(*this).t).start,
            (*(*this).t).start,
        );
        (*this).branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            &raw mut (*(*this).t).graph,
            CommonOperatorBuilder::Branch(
                &raw mut (*(*this).t).common,
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            cond,
            (*this).loop_,
        );
        (*this).if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            &raw mut (*(*this).t).graph,
            CommonOperatorBuilder::IfTrue(&raw mut (*(*this).t).common),
            (*this).branch,
        );
        (*this).exit = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            &raw mut (*(*this).t).graph,
            CommonOperatorBuilder::IfFalse(&raw mut (*(*this).t).common),
            (*this).branch,
        );
        Node::ReplaceInput((*this).loop_, 1, (*this).if_true);
    }

    #[inline]
    pub unsafe fn chain(this: *mut Self, control: *mut Node) { Node::ReplaceInput((*this).loop_, 0, control); }

    #[inline]
    pub unsafe fn nest(this: *mut Self, that: *mut Self) {
        Node::ReplaceInput((*that).loop_, 1, (*this).exit);
        Node::ReplaceInput((*this).loop_, 0, (*that).if_true);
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
            base: MachineGraph::Int32Constant(&raw mut (*(*w).t).jsgraph.base, b),
            inc: MachineGraph::Int32Constant(&raw mut (*(*w).t).jsgraph.base, k),
            phi: std::ptr::null_mut::<Node>(),
            add: std::ptr::null_mut::<Node>(),
        };
        Self::Build(&raw mut this, w);
        this
    }

    #[inline]
    pub unsafe fn new_Node_ptr(w: *mut While, b: *mut Node, k: *mut Node) -> Self {
        let mut this = Self { base: b, inc: k, phi: std::ptr::null_mut::<Node>(), add: std::ptr::null_mut::<Node>() };
        Self::Build(&raw mut this, w);
        this
    }

    #[inline]
    pub unsafe fn Build(this: *mut Self, w: *mut While) {
        (*this).phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            &raw mut (*(*w).t).graph,
            LoopFinderTester::op((*w).t, 2, false),
            (*this).base,
            (*this).base,
            (*w).loop_,
        );
        (*this).add =
            TFGraph::NewNode_Node_ptr_Node_ptr(&raw mut (*(*w).t).graph, kIntAdd.p(), (*this).phi, (*this).inc);
        Node::ReplaceInput((*this).phi, 1, (*this).add);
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
            val: MachineGraph::Int32Constant(&raw mut (*(*w).t).jsgraph.base, 13),
            phi: std::ptr::null_mut::<Node>(),
            store: std::ptr::null_mut::<Node>(),
        };
        Self::Build(&raw mut this, w);
        this
    }

    #[inline]
    pub unsafe fn Build(this: *mut Self, w: *mut While) {
        (*this).phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            &raw mut (*(*w).t).graph,
            LoopFinderTester::op((*w).t, 2, true),
            (*this).base,
            (*this).base,
            (*w).loop_,
        );
        (*this).store = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            &raw mut (*(*w).t).graph,
            kStore.p(),
            (*this).val,
            (*this).phi,
            (*w).loop_,
        );
        Node::ReplaceInput((*this).phi, 1, (*this).store);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest),
    pub delete: unsafe fn(*mut LoopAnalysisTest),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest),
    pub Setup: unsafe fn(*mut LoopAnalysisTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_VTABLE: rt::Const<(rt::VTable<LoopAnalysisTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_vtable {
        destroy: LoopAnalysisTest::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) = &raw const LoopAnalysisTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }

    #[inline]
    pub unsafe fn RunEdgeMatrix2(this: *mut Self, i: i32) {
        rt::check!(i >= 0 && i < 5, V8_Fatal, c"i >= 0 && i < 5");
        for j in 0..5i32 {
            for k in 0..5i32 {
                rt::local!(t, LoopFinderTester);
                LoopFinderTester::ctor(
                    t,
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                    ),
                );
                let _t = rt::guard(t);
                let p1 = MachineGraph::Int32Constant(&raw mut (*t).jsgraph.base, 11);
                let p2 = MachineGraph::Int32Constant(&raw mut (*t).jsgraph.base, 22);
                let p3 = MachineGraph::Int32Constant(&raw mut (*t).jsgraph.base, 33);
                // outer loop.
                let loop1 = TFGraph::NewNode_Node_ptr_Node_ptr(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::Loop(&raw mut (*t).common, 2, &FeedbackSource::new()),
                    (*t).start,
                    (*t).start,
                );
                let phi1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::Phi(&raw mut (*t).common, machine_representation::kWord32, 2),
                    (*t).one,
                    p1,
                    loop1,
                );
                let cond1 = TFGraph::NewNode_Node_ptr_Node_ptr(&raw mut (*t).graph, kIntAdd.p(), phi1, (*t).one);
                let branch1 = TFGraph::NewNode_Node_ptr_Node_ptr(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::Branch(
                        &raw mut (*t).common,
                        branch_hint::kNone,
                        branch_semantics::kUnspecified,
                    ),
                    cond1,
                    loop1,
                );
                let if_true1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::IfTrue(&raw mut (*t).common),
                    branch1,
                );
                let exit1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::IfFalse(&raw mut (*t).common),
                    branch1,
                );
                // inner loop.
                let loop2 = TFGraph::NewNode_Node_ptr_Node_ptr(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::Loop(&raw mut (*t).common, 2, &FeedbackSource::new()),
                    if_true1,
                    (*t).start,
                );
                let phi2 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::Phi(&raw mut (*t).common, machine_representation::kWord32, 2),
                    (*t).one,
                    p2,
                    loop2,
                );
                let cond2 = TFGraph::NewNode_Node_ptr_Node_ptr(&raw mut (*t).graph, kIntAdd.p(), phi2, p3);
                let branch2 = TFGraph::NewNode_Node_ptr_Node_ptr(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::Branch(
                        &raw mut (*t).common,
                        branch_hint::kNone,
                        branch_semantics::kUnspecified,
                    ),
                    cond2,
                    loop2,
                );
                let if_true2 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::IfTrue(&raw mut (*t).common),
                    branch2,
                );
                let exit2 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::IfFalse(&raw mut (*t).common),
                    branch2,
                );
                Node::ReplaceInput(loop2, 1, if_true2);
                Node::ReplaceInput(loop1, 1, exit2);
                let zero = TFGraph::NewNode(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::Int32Constant(&raw mut (*t).common, 0),
                );
                let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::Return(&raw mut (*t).common, 1),
                    zero,
                    phi1,
                    (*t).start,
                    exit1,
                );
                TFGraph::SetEnd(&raw mut (*t).graph, ret_);
                let mut choices: [*mut Node; 5] = [p1, phi1, cond1, phi2, cond2];
                Node::ReplaceUses(p1, *(&raw mut choices as *mut *mut Node).offset(i as isize));
                Node::ReplaceUses(p2, *(&raw mut choices as *mut *mut Node).offset(j as isize));
                Node::ReplaceUses(p3, *(&raw mut choices as *mut *mut Node).offset(k as isize));
                let mut header1: [*mut Node; 2] = [loop1, phi1];
                let mut body1: [*mut Node; 9] =
                    [cond1, branch1, if_true1, exit2, loop2, phi2, cond2, branch2, if_true2];
                LoopFinderTester::CheckLoop(
                    t,
                    &raw mut header1 as *mut *mut Node,
                    2,
                    &raw mut body1 as *mut *mut Node,
                    9,
                );
                let mut header2: [*mut Node; 2] = [loop2, phi2];
                let mut body2: [*mut Node; 3] = [cond2, branch2, if_true2];
                LoopFinderTester::CheckLoop(
                    t,
                    &raw mut header2 as *mut *mut Node,
                    2,
                    &raw mut body2 as *mut *mut Node,
                    3,
                );
                let mut chain: [*mut Node; 2] = [loop1, loop2];
                LoopFinderTester::CheckNestedLoops(t, &raw mut chain as *mut *mut Node, 2);
            }
        }
    }

    /// Generates a triply-nested loop with extra edges between the phis and
    /// conditions according to the edge choice parameters.
    #[inline]
    pub unsafe fn RunEdgeMatrix3(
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
        rt::local!(t, LoopFinderTester);
        LoopFinderTester::ctor(
            t,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _t = rt::guard(t);
        let p1a = MachineGraph::Int32Constant(&raw mut (*t).jsgraph.base, 11);
        let p1b = MachineGraph::Int32Constant(&raw mut (*t).jsgraph.base, 22);
        let p1c = MachineGraph::Int32Constant(&raw mut (*t).jsgraph.base, 33);
        let p2a = MachineGraph::Int32Constant(&raw mut (*t).jsgraph.base, 44);
        let p2b = MachineGraph::Int32Constant(&raw mut (*t).jsgraph.base, 55);
        let p2c = MachineGraph::Int32Constant(&raw mut (*t).jsgraph.base, 66);
        let p3a = MachineGraph::Int32Constant(&raw mut (*t).jsgraph.base, 77);
        let p3b = MachineGraph::Int32Constant(&raw mut (*t).jsgraph.base, 88);
        let p3c = MachineGraph::Int32Constant(&raw mut (*t).jsgraph.base, 99);
        // L1 depth = 0
        let loop1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            &raw mut (*t).graph,
            CommonOperatorBuilder::Loop(&raw mut (*t).common, 2, &FeedbackSource::new()),
            (*t).start,
            (*t).start,
        );
        let phi1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            &raw mut (*t).graph,
            CommonOperatorBuilder::Phi(&raw mut (*t).common, machine_representation::kWord32, 2),
            p1a,
            p1c,
            loop1,
        );
        let cond1 = TFGraph::NewNode_Node_ptr_Node_ptr(&raw mut (*t).graph, kIntAdd.p(), phi1, p1b);
        let branch1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            &raw mut (*t).graph,
            CommonOperatorBuilder::Branch(&raw mut (*t).common, branch_hint::kNone, branch_semantics::kUnspecified),
            cond1,
            loop1,
        );
        let if_true1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            &raw mut (*t).graph,
            CommonOperatorBuilder::IfTrue(&raw mut (*t).common),
            branch1,
        );
        let exit1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            &raw mut (*t).graph,
            CommonOperatorBuilder::IfFalse(&raw mut (*t).common),
            branch1,
        );
        // L2 depth = 1
        let loop2 = TFGraph::NewNode_Node_ptr_Node_ptr(
            &raw mut (*t).graph,
            CommonOperatorBuilder::Loop(&raw mut (*t).common, 2, &FeedbackSource::new()),
            if_true1,
            (*t).start,
        );
        let phi2 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            &raw mut (*t).graph,
            CommonOperatorBuilder::Phi(&raw mut (*t).common, machine_representation::kWord32, 2),
            p2a,
            p2c,
            loop2,
        );
        let cond2 = TFGraph::NewNode_Node_ptr_Node_ptr(&raw mut (*t).graph, kIntAdd.p(), phi2, p2b);
        let branch2 = TFGraph::NewNode_Node_ptr_Node_ptr(
            &raw mut (*t).graph,
            CommonOperatorBuilder::Branch(&raw mut (*t).common, branch_hint::kNone, branch_semantics::kUnspecified),
            cond2,
            loop2,
        );
        let if_true2 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            &raw mut (*t).graph,
            CommonOperatorBuilder::IfTrue(&raw mut (*t).common),
            branch2,
        );
        let exit2 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            &raw mut (*t).graph,
            CommonOperatorBuilder::IfFalse(&raw mut (*t).common),
            branch2,
        );
        // L3 depth = 2
        let loop3 = TFGraph::NewNode_Node_ptr_Node_ptr(
            &raw mut (*t).graph,
            CommonOperatorBuilder::Loop(&raw mut (*t).common, 2, &FeedbackSource::new()),
            if_true2,
            (*t).start,
        );
        let phi3 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            &raw mut (*t).graph,
            CommonOperatorBuilder::Phi(&raw mut (*t).common, machine_representation::kWord32, 2),
            p3a,
            p3c,
            loop3,
        );
        let cond3 = TFGraph::NewNode_Node_ptr_Node_ptr(&raw mut (*t).graph, kIntAdd.p(), phi3, p3b);
        let branch3 = TFGraph::NewNode_Node_ptr_Node_ptr(
            &raw mut (*t).graph,
            CommonOperatorBuilder::Branch(&raw mut (*t).common, branch_hint::kNone, branch_semantics::kUnspecified),
            cond3,
            loop3,
        );
        let if_true3 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            &raw mut (*t).graph,
            CommonOperatorBuilder::IfTrue(&raw mut (*t).common),
            branch3,
        );
        let exit3 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            &raw mut (*t).graph,
            CommonOperatorBuilder::IfFalse(&raw mut (*t).common),
            branch3,
        );
        Node::ReplaceInput(loop3, 1, if_true3);
        Node::ReplaceInput(loop2, 1, exit3);
        Node::ReplaceInput(loop1, 1, exit2);
        let zero = TFGraph::NewNode(&raw mut (*t).graph, CommonOperatorBuilder::Int32Constant(&raw mut (*t).common, 0));
        let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
            &raw mut (*t).graph,
            CommonOperatorBuilder::Return(&raw mut (*t).common, 1),
            zero,
            phi1,
            (*t).start,
            exit1,
        );
        TFGraph::SetEnd(&raw mut (*t).graph, ret_);
        // Mutate the graph according to the edge choices.

        let mut o1: [*mut Node; 1] = [(*t).one];
        let mut o2: [*mut Node; 3] = [(*t).one, phi1, cond1];
        let mut o3: [*mut Node; 5] = [(*t).one, phi1, cond1, phi2, cond2];
        Node::ReplaceUses(p1a, *(&raw mut o1 as *mut *mut Node).offset(c1a as isize));
        Node::ReplaceUses(p1b, *(&raw mut o1 as *mut *mut Node).offset(c1b as isize));
        Node::ReplaceUses(p2a, *(&raw mut o2 as *mut *mut Node).offset(c2a as isize));
        Node::ReplaceUses(p2b, *(&raw mut o2 as *mut *mut Node).offset(c2b as isize));
        Node::ReplaceUses(p3a, *(&raw mut o3 as *mut *mut Node).offset(c3a as isize));
        Node::ReplaceUses(p3b, *(&raw mut o3 as *mut *mut Node).offset(c3b as isize));
        let mut l2: [*mut Node; 4] = [phi1, cond1, phi2, cond2];
        let mut l3: [*mut Node; 6] = [phi1, cond1, phi2, cond2, phi3, cond3];
        Node::ReplaceUses(p1c, *(&raw mut l2 as *mut *mut Node).offset(c1c as isize));
        Node::ReplaceUses(p2c, *(&raw mut l3 as *mut *mut Node).offset(c2c as isize));
        Node::ReplaceUses(p3c, *(&raw mut l3 as *mut *mut Node).offset(c3c as isize));
        // Run the tests and verify loop structure.

        let mut chain: [*mut Node; 3] = [loop1, loop2, loop3];
        LoopFinderTester::CheckNestedLoops(t, &raw mut chain as *mut *mut Node, 3);
        let mut header1: [*mut Node; 2] = [loop1, phi1];
        let mut body1: [*mut Node; 15] = [
            cond1, branch1, if_true1, exit2, loop2, phi2, cond2, branch2, if_true2, exit3, loop3, phi3, cond3, branch3,
            if_true3,
        ];
        LoopFinderTester::CheckLoop(t, &raw mut header1 as *mut *mut Node, 2, &raw mut body1 as *mut *mut Node, 15);
        let mut header2: [*mut Node; 2] = [loop2, phi2];
        let mut body2: [*mut Node; 9] = [cond2, branch2, if_true2, exit3, loop3, phi3, cond3, branch3, if_true3];
        LoopFinderTester::CheckLoop(t, &raw mut header2 as *mut *mut Node, 2, &raw mut body2 as *mut *mut Node, 9);
        let mut header3: [*mut Node; 2] = [loop3, phi3];
        let mut body3: [*mut Node; 3] = [cond3, branch3, if_true3];
        LoopFinderTester::CheckLoop(t, &raw mut header3 as *mut *mut Node, 2, &raw mut body3 as *mut *mut Node, 3);
    }

    /// Runs all combinations with a fixed {i}.
    #[inline]
    pub unsafe fn RunEdgeMatrix3_i(this: *mut Self, i: i32) {
        for a in 0..1i32 {
            for b in 0..1i32 {
                for c in 0..4i32 {
                    for d in 0..3i32 {
                        for e in 0..3i32 {
                            for f in 0..6i32 {
                                for g in 0..5i32 {
                                    for h in 0..5i32 {
                                        Self::RunEdgeMatrix3(this, a, b, c, d, e, f, g, h, i);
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
    pub unsafe fn RunManyChainedLoops_i(this: *mut Self, count: i32) {
        rt::local!(t, LoopFinderTester);
        LoopFinderTester::ctor(
            t,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _t = rt::guard(t);
        let nodes = Zone::internal_AllocateArray_usize_115_76b27::<*mut Node>(
            LoopFinderTester::zone(t),
            count.wrapping_mul(4) as usize,
        );
        let k11 = MachineGraph::Int32Constant(&raw mut (*t).jsgraph.base, 11);
        let k12 = MachineGraph::Int32Constant(&raw mut (*t).jsgraph.base, 12);
        let mut last = (*t).start;
        // Build loops.
        for i in 0..count {
            let loop_ = TFGraph::NewNode_Node_ptr_Node_ptr(
                &raw mut (*t).graph,
                CommonOperatorBuilder::Loop(&raw mut (*t).common, 2, &FeedbackSource::new()),
                last,
                (*t).start,
            );
            let phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                &raw mut (*t).graph,
                CommonOperatorBuilder::Phi(&raw mut (*t).common, machine_representation::kWord32, 2),
                k11,
                k12,
                loop_,
            );
            let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                &raw mut (*t).graph,
                CommonOperatorBuilder::Branch(&raw mut (*t).common, branch_hint::kNone, branch_semantics::kUnspecified),
                phi,
                loop_,
            );
            let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                &raw mut (*t).graph,
                CommonOperatorBuilder::IfTrue(&raw mut (*t).common),
                branch,
            );
            let exit = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                &raw mut (*t).graph,
                CommonOperatorBuilder::IfFalse(&raw mut (*t).common),
                branch,
            );
            Node::ReplaceInput(loop_, 1, if_true);
            *nodes.offset(i.wrapping_mul(4) as isize) = loop_;
            *nodes.offset(i.wrapping_mul(4).wrapping_add(1) as isize) = phi;
            *nodes.offset(i.wrapping_mul(4).wrapping_add(2) as isize) = branch;
            *nodes.offset(i.wrapping_mul(4).wrapping_add(3) as isize) = if_true;
            last = exit;
        }
        let zero = TFGraph::NewNode(&raw mut (*t).graph, CommonOperatorBuilder::Int32Constant(&raw mut (*t).common, 0));
        let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
            &raw mut (*t).graph,
            CommonOperatorBuilder::Return(&raw mut (*t).common, 1),
            zero,
            (*t).p0,
            (*t).start,
            last,
        );
        TFGraph::SetEnd(&raw mut (*t).graph, ret_);
        // Verify loops.
        for i in 0..count {
            LoopFinderTester::CheckLoop(
                t,
                nodes.offset(i.wrapping_mul(4) as isize),
                2,
                nodes.offset(i.wrapping_mul(4) as isize).add(2),
                2,
            );
        }
    }

    #[inline]
    pub unsafe fn RunManyNestedLoops_i(this: *mut Self, count: i32) {
        rt::local!(t, LoopFinderTester);
        LoopFinderTester::ctor(
            t,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _t = rt::guard(t);
        let nodes = Zone::internal_AllocateArray_usize_115_76b27::<*mut Node>(
            LoopFinderTester::zone(t),
            count.wrapping_mul(5) as usize,
        );
        let k11 = MachineGraph::Int32Constant(&raw mut (*t).jsgraph.base, 11);
        let k12 = MachineGraph::Int32Constant(&raw mut (*t).jsgraph.base, 12);
        let mut outer: *mut Node = std::ptr::null_mut::<Node>();
        let mut entry = (*t).start;
        // Build loops.
        let zero = TFGraph::NewNode(&raw mut (*t).graph, CommonOperatorBuilder::Int32Constant(&raw mut (*t).common, 0));
        for i in 0..count {
            let loop_ = TFGraph::NewNode_Node_ptr_Node_ptr(
                &raw mut (*t).graph,
                CommonOperatorBuilder::Loop(&raw mut (*t).common, 2, &FeedbackSource::new()),
                entry,
                (*t).start,
            );
            let phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                &raw mut (*t).graph,
                CommonOperatorBuilder::Phi(&raw mut (*t).common, machine_representation::kWord32, 2),
                k11,
                k12,
                loop_,
            );
            let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                &raw mut (*t).graph,
                CommonOperatorBuilder::Branch(&raw mut (*t).common, branch_hint::kNone, branch_semantics::kUnspecified),
                phi,
                loop_,
            );
            let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                &raw mut (*t).graph,
                CommonOperatorBuilder::IfTrue(&raw mut (*t).common),
                branch,
            );
            let exit = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                &raw mut (*t).graph,
                CommonOperatorBuilder::IfFalse(&raw mut (*t).common),
                branch,
            );
            *nodes.offset(i.wrapping_mul(5) as isize) = exit; // outside
            *nodes.offset(i.wrapping_mul(5).wrapping_add(1) as isize) = loop_; // header
            *nodes.offset(i.wrapping_mul(5).wrapping_add(2) as isize) = phi; // header
            *nodes.offset(i.wrapping_mul(5).wrapping_add(3) as isize) = branch; // body
            *nodes.offset(i.wrapping_mul(5).wrapping_add(4) as isize) = if_true; // body
            if !outer.is_null() {
                // inner loop.
                Node::ReplaceInput(outer, 1, exit);
            } else {
                // outer loop.
                let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::Return(&raw mut (*t).common, 1),
                    zero,
                    (*t).p0,
                    (*t).start,
                    exit,
                );
                TFGraph::SetEnd(&raw mut (*t).graph, ret_);
            }
            outer = loop_;
            entry = if_true;
        }
        Node::ReplaceInput(outer, 1, entry); // innermost loop.
        // Verify loops.
        for i in 0..count {
            let k = i.wrapping_mul(5);
            LoopFinderTester::CheckLoop(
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
pub struct LoopAnalysisTest_LaLoop1_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaLoop1_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaLoop1_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaLoop1_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaLoop1_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaLoop1_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaLoop1_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaLoop1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaLoop1_Test_VTABLE: rt::Const<(rt::VTable<LoopAnalysisTest_LaLoop1_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoopAnalysisTest_LaLoop1_Test_vtable {
            destroy: LoopAnalysisTest_LaLoop1_Test::dtor,
            delete: |p0| unsafe {
                LoopAnalysisTest_LaLoop1_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LoopAnalysisTest_LaLoop1_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LoopAnalysisTest_LaLoop1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaLoop1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // One loop.
        rt::local!(t, LoopFinderTester);
        LoopFinderTester::ctor(
            t,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _t = rt::guard(t);
        rt::local!(w, While);
        While::ctor(w, t, (*t).p0);
        LoopFinderTester::Return(t, (*t).p0, (*t).start, (*w).exit);
        let mut chain: [*mut Node; 1] = [(*w).loop_];
        LoopFinderTester::CheckNestedLoops(t, &raw mut chain as *mut *mut Node, 1);
        let mut header: [*mut Node; 1] = [(*w).loop_];
        let mut body: [*mut Node; 2] = [(*w).branch, (*w).if_true];
        LoopFinderTester::CheckLoop(t, &raw mut header as *mut *mut Node, 1, &raw mut body as *mut *mut Node, 2);
    }
}

pub static LoopAnalysisTest_LaLoop1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaLoop1_Test_test_info_() {
    *LoopAnalysisTest_LaLoop1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_02a1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaLoop1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                508,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                508,
            ),
            unique_ptr_02a1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaLoop1_Test>>(TestFactoryImpl::<
                    LoopAnalysisTest_LaLoop1_Test,
                >::internal_new_63577(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaLoop1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaLoop1phi_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaLoop1phi_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaLoop1phi_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaLoop1phi_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaLoop1phi_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaLoop1phi_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaLoop1phi_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaLoop1phi_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaLoop1phi_Test_VTABLE: rt::Const<(rt::VTable<LoopAnalysisTest_LaLoop1phi_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoopAnalysisTest_LaLoop1phi_Test_vtable {
            destroy: LoopAnalysisTest_LaLoop1phi_Test::dtor,
            delete: |p0| unsafe {
                LoopAnalysisTest_LaLoop1phi_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LoopAnalysisTest_LaLoop1phi_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LoopAnalysisTest_LaLoop1phi_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaLoop1phi_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // One loop with a simple phi.
        rt::local!(t, LoopFinderTester);
        LoopFinderTester::ctor(
            t,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _t = rt::guard(t);
        rt::local!(w, While);
        While::ctor(w, t, (*t).p0);
        let phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            &raw mut (*t).graph,
            CommonOperatorBuilder::Phi(&raw mut (*t).common, machine_representation::kTagged, 2),
            (*t).zero,
            (*t).one,
            (*w).loop_,
        );
        LoopFinderTester::Return(t, phi, (*t).start, (*w).exit);
        let mut chain: [*mut Node; 1] = [(*w).loop_];
        LoopFinderTester::CheckNestedLoops(t, &raw mut chain as *mut *mut Node, 1);
        let mut header: [*mut Node; 2] = [(*w).loop_, phi];
        let mut body: [*mut Node; 2] = [(*w).branch, (*w).if_true];
        LoopFinderTester::CheckLoop(t, &raw mut header as *mut *mut Node, 2, &raw mut body as *mut *mut Node, 2);
    }
}

pub static LoopAnalysisTest_LaLoop1phi_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaLoop1phi_Test_test_info_() {
    *LoopAnalysisTest_LaLoop1phi_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b45f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaLoop1phi".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                522,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                522,
            ),
            unique_ptr_b45f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaLoop1phi_Test>>(TestFactoryImpl::<
                    LoopAnalysisTest_LaLoop1phi_Test,
                >::internal_new_136a1(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaLoop1phi_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaLoop1c_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaLoop1c_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaLoop1c_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaLoop1c_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaLoop1c_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaLoop1c_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaLoop1c_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaLoop1c_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaLoop1c_Test_VTABLE: rt::Const<(rt::VTable<LoopAnalysisTest_LaLoop1c_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoopAnalysisTest_LaLoop1c_Test_vtable {
            destroy: LoopAnalysisTest_LaLoop1c_Test::dtor,
            delete: |p0| unsafe {
                LoopAnalysisTest_LaLoop1c_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LoopAnalysisTest_LaLoop1c_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LoopAnalysisTest_LaLoop1c_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaLoop1c_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // One loop with a counter.
        rt::local!(t, LoopFinderTester);
        LoopFinderTester::ctor(
            t,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _t = rt::guard(t);
        rt::local!(w, While);
        While::ctor(w, t, (*t).p0);
        let c = Counter::new(w, 0, 1);
        LoopFinderTester::Return(t, c.phi, (*t).start, (*w).exit);
        let mut chain: [*mut Node; 1] = [(*w).loop_];
        LoopFinderTester::CheckNestedLoops(t, &raw mut chain as *mut *mut Node, 1);
        let mut header: [*mut Node; 2] = [(*w).loop_, c.phi];
        let mut body: [*mut Node; 3] = [(*w).branch, (*w).if_true, c.add];
        LoopFinderTester::CheckLoop(t, &raw mut header as *mut *mut Node, 2, &raw mut body as *mut *mut Node, 3);
    }
}

pub static LoopAnalysisTest_LaLoop1c_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaLoop1c_Test_test_info_() {
    *LoopAnalysisTest_LaLoop1c_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0318_f0318);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaLoop1c".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                538,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                538,
            ),
            __Cr_unique_ptr_0318_f0318::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaLoop1c_Test>>(TestFactoryImpl::<
                    LoopAnalysisTest_LaLoop1c_Test,
                >::internal_new_0ff81(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaLoop1c_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaLoop1e_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaLoop1e_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaLoop1e_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaLoop1e_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaLoop1e_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaLoop1e_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaLoop1e_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaLoop1e_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaLoop1e_Test_VTABLE: rt::Const<(rt::VTable<LoopAnalysisTest_LaLoop1e_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoopAnalysisTest_LaLoop1e_Test_vtable {
            destroy: LoopAnalysisTest_LaLoop1e_Test::dtor,
            delete: |p0| unsafe {
                LoopAnalysisTest_LaLoop1e_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LoopAnalysisTest_LaLoop1e_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LoopAnalysisTest_LaLoop1e_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaLoop1e_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // One loop with an effect phi.
        rt::local!(t, LoopFinderTester);
        LoopFinderTester::ctor(
            t,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _t = rt::guard(t);
        rt::local!(w, While);
        While::ctor(w, t, (*t).p0);
        let c = StoreLoop::new(w);
        LoopFinderTester::Return(t, (*t).p0, c.phi, (*w).exit);
        let mut chain: [*mut Node; 1] = [(*w).loop_];
        LoopFinderTester::CheckNestedLoops(t, &raw mut chain as *mut *mut Node, 1);
        let mut header: [*mut Node; 2] = [(*w).loop_, c.phi];
        let mut body: [*mut Node; 3] = [(*w).branch, (*w).if_true, c.store];
        LoopFinderTester::CheckLoop(t, &raw mut header as *mut *mut Node, 2, &raw mut body as *mut *mut Node, 3);
    }
}

pub static LoopAnalysisTest_LaLoop1e_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaLoop1e_Test_test_info_() {
    *LoopAnalysisTest_LaLoop1e_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2d54);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaLoop1e".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                553,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                553,
            ),
            unique_ptr_2d54::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaLoop1e_Test>>(TestFactoryImpl::<
                    LoopAnalysisTest_LaLoop1e_Test,
                >::internal_new_528fe(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaLoop1e_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaLoop1d_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaLoop1d_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaLoop1d_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaLoop1d_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaLoop1d_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaLoop1d_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaLoop1d_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaLoop1d_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaLoop1d_Test_VTABLE: rt::Const<(rt::VTable<LoopAnalysisTest_LaLoop1d_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoopAnalysisTest_LaLoop1d_Test_vtable {
            destroy: LoopAnalysisTest_LaLoop1d_Test::dtor,
            delete: |p0| unsafe {
                LoopAnalysisTest_LaLoop1d_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LoopAnalysisTest_LaLoop1d_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LoopAnalysisTest_LaLoop1d_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaLoop1d_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // One loop with two counters.
        rt::local!(t, LoopFinderTester);
        LoopFinderTester::ctor(
            t,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _t = rt::guard(t);
        rt::local!(w, While);
        While::ctor(w, t, (*t).p0);
        let c1 = Counter::new(w, 0, 1);
        let c2 = Counter::new(w, 1, 1);
        LoopFinderTester::Return(
            t,
            TFGraph::NewNode_Node_ptr_Node_ptr(&raw mut (*t).graph, kIntAdd.p(), c1.phi, c2.phi),
            (*t).start,
            (*w).exit,
        );
        let mut chain: [*mut Node; 1] = [(*w).loop_];
        LoopFinderTester::CheckNestedLoops(t, &raw mut chain as *mut *mut Node, 1);
        let mut header: [*mut Node; 3] = [(*w).loop_, c1.phi, c2.phi];
        let mut body: [*mut Node; 4] = [(*w).branch, (*w).if_true, c1.add, c2.add];
        LoopFinderTester::CheckLoop(t, &raw mut header as *mut *mut Node, 3, &raw mut body as *mut *mut Node, 4);
    }
}

pub static LoopAnalysisTest_LaLoop1d_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaLoop1d_Test_test_info_() {
    *LoopAnalysisTest_LaLoop1d_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ef28);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaLoop1d".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                568,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                568,
            ),
            unique_ptr_ef28::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaLoop1d_Test>>(TestFactoryImpl::<
                    LoopAnalysisTest_LaLoop1d_Test,
                >::internal_new_be618(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaLoop1d_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaLoop2_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaLoop2_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaLoop2_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaLoop2_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaLoop2_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaLoop2_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaLoop2_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaLoop2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaLoop2_Test_VTABLE: rt::Const<(rt::VTable<LoopAnalysisTest_LaLoop2_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoopAnalysisTest_LaLoop2_Test_vtable {
            destroy: LoopAnalysisTest_LaLoop2_Test::dtor,
            delete: |p0| unsafe {
                LoopAnalysisTest_LaLoop2_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LoopAnalysisTest_LaLoop2_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LoopAnalysisTest_LaLoop2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaLoop2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // One loop following another.
        rt::local!(t, LoopFinderTester);
        LoopFinderTester::ctor(
            t,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _t = rt::guard(t);
        rt::local!(w1, While);
        While::ctor(w1, t, (*t).p0);
        rt::local!(w2, While);
        While::ctor(w2, t, (*t).p0);
        While::chain(w2, (*w1).exit);
        LoopFinderTester::Return(t, (*t).p0, (*t).start, (*w2).exit);
        {
            let mut chain: [*mut Node; 1] = [(*w1).loop_];
            LoopFinderTester::CheckNestedLoops(t, &raw mut chain as *mut *mut Node, 1);
            let mut header: [*mut Node; 1] = [(*w1).loop_];
            let mut body: [*mut Node; 2] = [(*w1).branch, (*w1).if_true];
            LoopFinderTester::CheckLoop(t, &raw mut header as *mut *mut Node, 1, &raw mut body as *mut *mut Node, 2);
        }
        let mut chain: [*mut Node; 1] = [(*w2).loop_];
        LoopFinderTester::CheckNestedLoops(t, &raw mut chain as *mut *mut Node, 1);
        let mut header: [*mut Node; 1] = [(*w2).loop_];
        let mut body: [*mut Node; 2] = [(*w2).branch, (*w2).if_true];
        LoopFinderTester::CheckLoop(t, &raw mut header as *mut *mut Node, 1, &raw mut body as *mut *mut Node, 2);
    }
}

pub static LoopAnalysisTest_LaLoop2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaLoop2_Test_test_info_() {
    *LoopAnalysisTest_LaLoop2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_34ef);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaLoop2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                584,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                584,
            ),
            unique_ptr_34ef::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaLoop2_Test>>(TestFactoryImpl::<
                    LoopAnalysisTest_LaLoop2_Test,
                >::internal_new_6d94e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaLoop2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaLoop2c_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaLoop2c_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaLoop2c_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaLoop2c_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaLoop2c_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaLoop2c_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaLoop2c_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaLoop2c_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaLoop2c_Test_VTABLE: rt::Const<(rt::VTable<LoopAnalysisTest_LaLoop2c_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoopAnalysisTest_LaLoop2c_Test_vtable {
            destroy: LoopAnalysisTest_LaLoop2c_Test::dtor,
            delete: |p0| unsafe {
                LoopAnalysisTest_LaLoop2c_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LoopAnalysisTest_LaLoop2c_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LoopAnalysisTest_LaLoop2c_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaLoop2c_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // One loop following another, each with counters.
        rt::local!(t, LoopFinderTester);
        LoopFinderTester::ctor(
            t,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _t = rt::guard(t);
        rt::local!(w1, While);
        While::ctor(w1, t, (*t).p0);
        rt::local!(w2, While);
        While::ctor(w2, t, (*t).p0);
        let c1 = Counter::new(w1, 0, 1);
        let c2 = Counter::new(w2, 0, 1);
        While::chain(w2, (*w1).exit);
        LoopFinderTester::Return(
            t,
            TFGraph::NewNode_Node_ptr_Node_ptr(&raw mut (*t).graph, kIntAdd.p(), c1.phi, c2.phi),
            (*t).start,
            (*w2).exit,
        );
        {
            let mut chain: [*mut Node; 1] = [(*w1).loop_];
            LoopFinderTester::CheckNestedLoops(t, &raw mut chain as *mut *mut Node, 1);
            let mut header: [*mut Node; 2] = [(*w1).loop_, c1.phi];
            let mut body: [*mut Node; 3] = [(*w1).branch, (*w1).if_true, c1.add];
            LoopFinderTester::CheckLoop(t, &raw mut header as *mut *mut Node, 2, &raw mut body as *mut *mut Node, 3);
        }
        let mut chain: [*mut Node; 1] = [(*w2).loop_];
        LoopFinderTester::CheckNestedLoops(t, &raw mut chain as *mut *mut Node, 1);
        let mut header: [*mut Node; 2] = [(*w2).loop_, c2.phi];
        let mut body: [*mut Node; 3] = [(*w2).branch, (*w2).if_true, c2.add];
        LoopFinderTester::CheckLoop(t, &raw mut header as *mut *mut Node, 2, &raw mut body as *mut *mut Node, 3);
    }
}

pub static LoopAnalysisTest_LaLoop2c_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaLoop2c_Test_test_info_() {
    *LoopAnalysisTest_LaLoop2c_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_efc9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaLoop2c".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                611,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                611,
            ),
            unique_ptr_efc9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaLoop2c_Test>>(TestFactoryImpl::<
                    LoopAnalysisTest_LaLoop2c_Test,
                >::internal_new_211cc(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaLoop2c_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaLoop2cc_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaLoop2cc_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaLoop2cc_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaLoop2cc_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaLoop2cc_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaLoop2cc_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaLoop2cc_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaLoop2cc_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaLoop2cc_Test_VTABLE: rt::Const<(rt::VTable<LoopAnalysisTest_LaLoop2cc_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoopAnalysisTest_LaLoop2cc_Test_vtable {
            destroy: LoopAnalysisTest_LaLoop2cc_Test::dtor,
            delete: |p0| unsafe {
                LoopAnalysisTest_LaLoop2cc_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LoopAnalysisTest_LaLoop2cc_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LoopAnalysisTest_LaLoop2cc_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaLoop2cc_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // One loop following another; second loop uses phi from first.
        for i in 0..8i32 {
            rt::local!(t, LoopFinderTester);
            LoopFinderTester::ctor(
                t,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
            );
            let _t = rt::guard(t);
            rt::local!(w1, While);
            While::ctor(w1, t, (*t).p0);
            rt::local!(w2, While);
            While::ctor(w2, t, (*t).p0);
            let c1 = Counter::new(w1, 0, 1);
            // various usage scenarios for the second loop.
            let c2 = Counter::new_Node_ptr(
                w2,
                if (i & 1) != 0 { (*t).p0 } else { c1.phi },
                if (i & 2) != 0 { (*t).p0 } else { c1.phi },
            );
            if (i & 3) != 0 {
                Node::ReplaceInput((*w2).branch, 0, c1.phi);
            }
            While::chain(w2, (*w1).exit);
            LoopFinderTester::Return(
                t,
                TFGraph::NewNode_Node_ptr_Node_ptr(&raw mut (*t).graph, kIntAdd.p(), c1.phi, c2.phi),
                (*t).start,
                (*w2).exit,
            );
            {
                let mut chain: [*mut Node; 1] = [(*w1).loop_];
                LoopFinderTester::CheckNestedLoops(t, &raw mut chain as *mut *mut Node, 1);
                let mut header: [*mut Node; 2] = [(*w1).loop_, c1.phi];
                let mut body: [*mut Node; 3] = [(*w1).branch, (*w1).if_true, c1.add];
                LoopFinderTester::CheckLoop(
                    t,
                    &raw mut header as *mut *mut Node,
                    2,
                    &raw mut body as *mut *mut Node,
                    3,
                );
            }
            let mut chain: [*mut Node; 1] = [(*w2).loop_];
            LoopFinderTester::CheckNestedLoops(t, &raw mut chain as *mut *mut Node, 1);
            let mut header: [*mut Node; 2] = [(*w2).loop_, c2.phi];
            let mut body: [*mut Node; 3] = [(*w2).branch, (*w2).if_true, c2.add];
            LoopFinderTester::CheckLoop(t, &raw mut header as *mut *mut Node, 2, &raw mut body as *mut *mut Node, 3);
        }
    }
}

pub static LoopAnalysisTest_LaLoop2cc_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaLoop2cc_Test_test_info_() {
    *LoopAnalysisTest_LaLoop2cc_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_29e3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaLoop2cc".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                640,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                640,
            ),
            unique_ptr_29e3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaLoop2cc_Test>>(TestFactoryImpl::<
                    LoopAnalysisTest_LaLoop2cc_Test,
                >::internal_new_364d7(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaLoop2cc_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaNestedLoop1_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaNestedLoop1_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop1_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop1_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop1_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop1_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop1_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaNestedLoop1_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaNestedLoop1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaNestedLoop1_Test_vtable {
        destroy: LoopAnalysisTest_LaNestedLoop1_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaNestedLoop1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaNestedLoop1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaNestedLoop1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaNestedLoop1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // One loop nested in another.
        rt::local!(t, LoopFinderTester);
        LoopFinderTester::ctor(
            t,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _t = rt::guard(t);
        rt::local!(w1, While);
        While::ctor(w1, t, (*t).p0);
        rt::local!(w2, While);
        While::ctor(w2, t, (*t).p0);
        While::nest(w2, w1);
        LoopFinderTester::Return(t, (*t).p0, (*t).start, (*w1).exit);
        let mut chain: [*mut Node; 2] = [(*w1).loop_, (*w2).loop_];
        LoopFinderTester::CheckNestedLoops(t, &raw mut chain as *mut *mut Node, 2);
        let mut h1: [*mut Node; 1] = [(*w1).loop_];
        let mut b1: [*mut Node; 6] =
            [(*w1).branch, (*w1).if_true, (*w2).loop_, (*w2).branch, (*w2).if_true, (*w2).exit];
        LoopFinderTester::CheckLoop(t, &raw mut h1 as *mut *mut Node, 1, &raw mut b1 as *mut *mut Node, 6);
        let mut h2: [*mut Node; 1] = [(*w2).loop_];
        let mut b2: [*mut Node; 2] = [(*w2).branch, (*w2).if_true];
        LoopFinderTester::CheckLoop(t, &raw mut h2 as *mut *mut Node, 1, &raw mut b2 as *mut *mut Node, 2);
    }
}

pub static LoopAnalysisTest_LaNestedLoop1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaNestedLoop1_Test_test_info_() {
    *LoopAnalysisTest_LaNestedLoop1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b289);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaNestedLoop1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                675,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                675,
            ),
            unique_ptr_b289::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaNestedLoop1_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaNestedLoop1_Test,
                    >::internal_new_98214(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaNestedLoop1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaNestedLoop1c_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaNestedLoop1c_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop1c_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop1c_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop1c_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop1c_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop1c_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop1c_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaNestedLoop1c_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaNestedLoop1c_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaNestedLoop1c_Test_vtable {
        destroy: LoopAnalysisTest_LaNestedLoop1c_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaNestedLoop1c_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaNestedLoop1c_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaNestedLoop1c_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaNestedLoop1c_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // One loop nested in another, each with a counter.
        rt::local!(t, LoopFinderTester);
        LoopFinderTester::ctor(
            t,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _t = rt::guard(t);
        rt::local!(w1, While);
        While::ctor(w1, t, (*t).p0);
        rt::local!(w2, While);
        While::ctor(w2, t, (*t).p0);
        let c1 = Counter::new(w1, 0, 1);
        let c2 = Counter::new(w2, 0, 1);
        Node::ReplaceInput((*w2).branch, 0, c2.phi);
        While::nest(w2, w1);
        LoopFinderTester::Return(t, c1.phi, (*t).start, (*w1).exit);
        let mut chain: [*mut Node; 2] = [(*w1).loop_, (*w2).loop_];
        LoopFinderTester::CheckNestedLoops(t, &raw mut chain as *mut *mut Node, 2);
        let mut h1: [*mut Node; 2] = [(*w1).loop_, c1.phi];
        let mut b1: [*mut Node; 9] =
            [(*w1).branch, (*w1).if_true, (*w2).loop_, (*w2).branch, (*w2).if_true, (*w2).exit, c2.phi, c1.add, c2.add];
        LoopFinderTester::CheckLoop(t, &raw mut h1 as *mut *mut Node, 2, &raw mut b1 as *mut *mut Node, 9);
        let mut h2: [*mut Node; 2] = [(*w2).loop_, c2.phi];
        let mut b2: [*mut Node; 3] = [(*w2).branch, (*w2).if_true, c2.add];
        LoopFinderTester::CheckLoop(t, &raw mut h2 as *mut *mut Node, 2, &raw mut b2 as *mut *mut Node, 3);
    }
}

pub static LoopAnalysisTest_LaNestedLoop1c_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaNestedLoop1c_Test_test_info_() {
    *LoopAnalysisTest_LaNestedLoop1c_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_34a2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaNestedLoop1c".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                695,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                695,
            ),
            unique_ptr_34a2::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaNestedLoop1c_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaNestedLoop1c_Test,
                    >::internal_new_b168d(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaNestedLoop1c_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaNestedLoop1x_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaNestedLoop1x_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop1x_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop1x_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop1x_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop1x_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop1x_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop1x_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaNestedLoop1x_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaNestedLoop1x_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaNestedLoop1x_Test_vtable {
        destroy: LoopAnalysisTest_LaNestedLoop1x_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaNestedLoop1x_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaNestedLoop1x_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaNestedLoop1x_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaNestedLoop1x_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // One loop nested in another.
        rt::local!(t, LoopFinderTester);
        LoopFinderTester::ctor(
            t,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _t = rt::guard(t);
        rt::local!(w1, While);
        While::ctor(w1, t, (*t).p0);
        rt::local!(w2, While);
        While::ctor(w2, t, (*t).p0);
        While::nest(w2, w1);
        let op = CommonOperatorBuilder::Phi(&raw mut (*t).common, machine_representation::kWord32, 2);
        let p1a = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(&raw mut (*t).graph, op, (*t).p0, (*t).p0, (*w1).loop_);
        let p1b = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(&raw mut (*t).graph, op, (*t).p0, (*t).p0, (*w1).loop_);
        let p2a = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(&raw mut (*t).graph, op, p1a, (*t).p0, (*w2).loop_);
        let p2b = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(&raw mut (*t).graph, op, p1b, (*t).p0, (*w2).loop_);
        Node::ReplaceInput(p1a, 1, p2b);
        Node::ReplaceInput(p1b, 1, p2a);
        Node::ReplaceInput(p2a, 1, p2b);
        Node::ReplaceInput(p2b, 1, p2a);
        LoopFinderTester::Return(t, (*t).p0, (*t).start, (*w1).exit);
        let mut chain: [*mut Node; 2] = [(*w1).loop_, (*w2).loop_];
        LoopFinderTester::CheckNestedLoops(t, &raw mut chain as *mut *mut Node, 2);
        let mut h1: [*mut Node; 3] = [(*w1).loop_, p1a, p1b];
        let mut b1: [*mut Node; 8] =
            [(*w1).branch, (*w1).if_true, (*w2).loop_, p2a, p2b, (*w2).branch, (*w2).if_true, (*w2).exit];
        LoopFinderTester::CheckLoop(t, &raw mut h1 as *mut *mut Node, 3, &raw mut b1 as *mut *mut Node, 8);
        let mut h2: [*mut Node; 3] = [(*w2).loop_, p2a, p2b];
        let mut b2: [*mut Node; 2] = [(*w2).branch, (*w2).if_true];
        LoopFinderTester::CheckLoop(t, &raw mut h2 as *mut *mut Node, 3, &raw mut b2 as *mut *mut Node, 2);
    }
}

pub static LoopAnalysisTest_LaNestedLoop1x_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaNestedLoop1x_Test_test_info_() {
    *LoopAnalysisTest_LaNestedLoop1x_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_947f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaNestedLoop1x".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                719,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                719,
            ),
            unique_ptr_947f::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaNestedLoop1x_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaNestedLoop1x_Test,
                    >::internal_new_2c3f4(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaNestedLoop1x_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaNestedLoop2_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaNestedLoop2_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop2_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop2_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop2_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop2_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop2_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaNestedLoop2_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaNestedLoop2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaNestedLoop2_Test_vtable {
        destroy: LoopAnalysisTest_LaNestedLoop2_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaNestedLoop2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaNestedLoop2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaNestedLoop2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaNestedLoop2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Two loops nested in an outer loop.
        rt::local!(t, LoopFinderTester);
        LoopFinderTester::ctor(
            t,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _t = rt::guard(t);
        rt::local!(w1, While);
        While::ctor(w1, t, (*t).p0);
        rt::local!(w2, While);
        While::ctor(w2, t, (*t).p0);
        rt::local!(w3, While);
        While::ctor(w3, t, (*t).p0);
        While::nest(w2, w1);
        While::nest(w3, w1);
        While::chain(w3, (*w2).exit);
        LoopFinderTester::Return(t, (*t).p0, (*t).start, (*w1).exit);
        let mut chain1: [*mut Node; 2] = [(*w1).loop_, (*w2).loop_];
        LoopFinderTester::CheckNestedLoops(t, &raw mut chain1 as *mut *mut Node, 2);
        let mut chain2: [*mut Node; 2] = [(*w1).loop_, (*w3).loop_];
        LoopFinderTester::CheckNestedLoops(t, &raw mut chain2 as *mut *mut Node, 2);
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
        LoopFinderTester::CheckLoop(t, &raw mut h1 as *mut *mut Node, 1, &raw mut b1 as *mut *mut Node, 10);
        let mut h2: [*mut Node; 1] = [(*w2).loop_];
        let mut b2: [*mut Node; 2] = [(*w2).branch, (*w2).if_true];
        LoopFinderTester::CheckLoop(t, &raw mut h2 as *mut *mut Node, 1, &raw mut b2 as *mut *mut Node, 2);
        let mut h3: [*mut Node; 1] = [(*w3).loop_];
        let mut b3: [*mut Node; 2] = [(*w3).branch, (*w3).if_true];
        LoopFinderTester::CheckLoop(t, &raw mut h3 as *mut *mut Node, 1, &raw mut b3 as *mut *mut Node, 2);
    }
}

pub static LoopAnalysisTest_LaNestedLoop2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaNestedLoop2_Test_test_info_() {
    *LoopAnalysisTest_LaNestedLoop2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ede1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaNestedLoop2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                753,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                753,
            ),
            unique_ptr_ede1::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaNestedLoop2_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaNestedLoop2_Test,
                    >::internal_new_2ccac(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaNestedLoop2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaNestedLoop3_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaNestedLoop3_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop3_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop3_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop3_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop3_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop3_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaNestedLoop3_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaNestedLoop3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaNestedLoop3_Test_vtable {
        destroy: LoopAnalysisTest_LaNestedLoop3_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaNestedLoop3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaNestedLoop3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaNestedLoop3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaNestedLoop3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Three nested loops.
        rt::local!(t, LoopFinderTester);
        LoopFinderTester::ctor(
            t,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _t = rt::guard(t);
        rt::local!(w1, While);
        While::ctor(w1, t, (*t).p0);
        rt::local!(w2, While);
        While::ctor(w2, t, (*t).p0);
        rt::local!(w3, While);
        While::ctor(w3, t, (*t).p0);
        Node::ReplaceInput((*w2).loop_, 0, (*w1).if_true);
        Node::ReplaceInput((*w3).loop_, 0, (*w2).if_true);
        Node::ReplaceInput((*w2).loop_, 1, (*w3).exit);
        Node::ReplaceInput((*w1).loop_, 1, (*w2).exit);
        LoopFinderTester::Return(t, (*t).p0, (*t).start, (*w1).exit);
        let mut chain: [*mut Node; 3] = [(*w1).loop_, (*w2).loop_, (*w3).loop_];
        LoopFinderTester::CheckNestedLoops(t, &raw mut chain as *mut *mut Node, 3);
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
        LoopFinderTester::CheckLoop(t, &raw mut h1 as *mut *mut Node, 1, &raw mut b1 as *mut *mut Node, 10);
        let mut h2: [*mut Node; 1] = [(*w2).loop_];
        let mut b2: [*mut Node; 6] =
            [(*w2).branch, (*w2).if_true, (*w3).loop_, (*w3).branch, (*w3).if_true, (*w3).exit];
        LoopFinderTester::CheckLoop(t, &raw mut h2 as *mut *mut Node, 1, &raw mut b2 as *mut *mut Node, 6);
        let mut h3: [*mut Node; 1] = [(*w3).loop_];
        let mut b3: [*mut Node; 2] = [(*w3).branch, (*w3).if_true];
        LoopFinderTester::CheckLoop(t, &raw mut h3 as *mut *mut Node, 1, &raw mut b3 as *mut *mut Node, 2);
    }
}

pub static LoopAnalysisTest_LaNestedLoop3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaNestedLoop3_Test_test_info_() {
    *LoopAnalysisTest_LaNestedLoop3_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c594);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaNestedLoop3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                784,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                784,
            ),
            unique_ptr_c594::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaNestedLoop3_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaNestedLoop3_Test,
                    >::internal_new_4d425(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaNestedLoop3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaNestedLoop3c_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaNestedLoop3c_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop3c_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop3c_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop3c_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop3c_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop3c_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaNestedLoop3c_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaNestedLoop3c_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaNestedLoop3c_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaNestedLoop3c_Test_vtable {
        destroy: LoopAnalysisTest_LaNestedLoop3c_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaNestedLoop3c_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaNestedLoop3c_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaNestedLoop3c_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaNestedLoop3c_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Three nested loops with counters.
        rt::local!(t, LoopFinderTester);
        LoopFinderTester::ctor(
            t,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _t = rt::guard(t);
        rt::local!(w1, While);
        While::ctor(w1, t, (*t).p0);
        let c1 = Counter::new(w1, 0, 1);
        rt::local!(w2, While);
        While::ctor(w2, t, (*t).p0);
        let c2 = Counter::new(w2, 0, 1);
        rt::local!(w3, While);
        While::ctor(w3, t, (*t).p0);
        let c3 = Counter::new(w3, 0, 1);
        Node::ReplaceInput((*w2).loop_, 0, (*w1).if_true);
        Node::ReplaceInput((*w3).loop_, 0, (*w2).if_true);
        Node::ReplaceInput((*w2).loop_, 1, (*w3).exit);
        Node::ReplaceInput((*w1).loop_, 1, (*w2).exit);
        Node::ReplaceInput((*w1).branch, 0, c1.phi);
        Node::ReplaceInput((*w2).branch, 0, c2.phi);
        Node::ReplaceInput((*w3).branch, 0, c3.phi);
        LoopFinderTester::Return(t, c1.phi, (*t).start, (*w1).exit);
        let mut chain: [*mut Node; 3] = [(*w1).loop_, (*w2).loop_, (*w3).loop_];
        LoopFinderTester::CheckNestedLoops(t, &raw mut chain as *mut *mut Node, 3);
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
        LoopFinderTester::CheckLoop(t, &raw mut h1 as *mut *mut Node, 2, &raw mut b1 as *mut *mut Node, 15);
        let mut h2: [*mut Node; 2] = [(*w2).loop_, c2.phi];
        let mut b2: [*mut Node; 9] =
            [(*w2).branch, (*w2).if_true, c2.add, c3.add, c3.phi, (*w3).loop_, (*w3).branch, (*w3).if_true, (*w3).exit];
        LoopFinderTester::CheckLoop(t, &raw mut h2 as *mut *mut Node, 2, &raw mut b2 as *mut *mut Node, 9);
        let mut h3: [*mut Node; 2] = [(*w3).loop_, c3.phi];
        let mut b3: [*mut Node; 3] = [(*w3).branch, (*w3).if_true, c3.add];
        LoopFinderTester::CheckLoop(t, &raw mut h3 as *mut *mut Node, 2, &raw mut b3 as *mut *mut Node, 3);
    }
}

pub static LoopAnalysisTest_LaNestedLoop3c_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaNestedLoop3c_Test_test_info_() {
    *LoopAnalysisTest_LaNestedLoop3c_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6223_96223);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaNestedLoop3c".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                813,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                813,
            ),
            __Cr_unique_ptr_6223_96223::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaNestedLoop3c_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaNestedLoop3c_Test,
                    >::internal_new_bc00e(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaNestedLoop3c_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaMultipleExit1_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaMultipleExit1_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaMultipleExit1_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaMultipleExit1_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaMultipleExit1_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaMultipleExit1_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaMultipleExit1_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaMultipleExit1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaMultipleExit1_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaMultipleExit1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaMultipleExit1_Test_vtable {
        destroy: LoopAnalysisTest_LaMultipleExit1_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaMultipleExit1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaMultipleExit1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaMultipleExit1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaMultipleExit1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kMaxExits: i32 = 10;
        rt::local!(merge, [*mut Node; 11]);
        rt::local!(body, [*mut Node; 20]);
        // A single loop with {i} exits.
        for i in 1..kMaxExits {
            rt::local!(t, LoopFinderTester);
            LoopFinderTester::ctor(
                t,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
            );
            let _t = rt::guard(t);
            let cond = (*t).p0;
            let mut merge_count: i32 = 0;
            let mut body_count: i32 = 0;
            let loop_ = TFGraph::NewNode_Node_ptr_Node_ptr(
                &raw mut (*t).graph,
                CommonOperatorBuilder::Loop(&raw mut (*t).common, 2, &FeedbackSource::new()),
                (*t).start,
                (*t).start,
            );
            let mut last = loop_;
            for _ in 0..i {
                let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::Branch(
                        &raw mut (*t).common,
                        branch_hint::kNone,
                        branch_semantics::kUnspecified,
                    ),
                    cond,
                    last,
                );
                let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::IfTrue(&raw mut (*t).common),
                    branch,
                );
                let exit = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::IfFalse(&raw mut (*t).common),
                    branch,
                );
                last = if_true;
                let v_1 = body_count;
                body_count = v_1.wrapping_add(1);
                *(body as *mut *mut Node).offset(v_1 as isize) = branch;
                let v_2 = body_count;
                body_count = v_2.wrapping_add(1);
                *(body as *mut *mut Node).offset(v_2 as isize) = if_true;
                let v_3 = merge_count;
                merge_count = v_3.wrapping_add(1);
                *(merge as *mut *mut Node).offset(v_3 as isize) = exit;
            }
            Node::ReplaceInput(loop_, 1, last); // form loop backedge.
            let end = TFGraph::NewNode_i32(
                &raw mut (*t).graph,
                CommonOperatorBuilder::Merge(&raw mut (*t).common, i),
                i,
                merge as *const *mut Node,
                false,
            ); // form exit.
            TFGraph::SetEnd(&raw mut (*t).graph, end);
            let mut h: [*mut Node; 1] = [loop_];
            LoopFinderTester::CheckLoop(t, &raw mut h as *mut *mut Node, 1, body as *mut *mut Node, body_count);
        }
    }
}

pub static LoopAnalysisTest_LaMultipleExit1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaMultipleExit1_Test_test_info_() {
    *LoopAnalysisTest_LaMultipleExit1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7ca7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaMultipleExit1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                850,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                850,
            ),
            unique_ptr_7ca7::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaMultipleExit1_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaMultipleExit1_Test,
                    >::internal_new_f5898(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaMultipleExit1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaMultipleBackedge1_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaMultipleBackedge1_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaMultipleBackedge1_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaMultipleBackedge1_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaMultipleBackedge1_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaMultipleBackedge1_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaMultipleBackedge1_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaMultipleBackedge1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaMultipleBackedge1_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaMultipleBackedge1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaMultipleBackedge1_Test_vtable {
        destroy: LoopAnalysisTest_LaMultipleBackedge1_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaMultipleBackedge1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaMultipleBackedge1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaMultipleBackedge1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaMultipleBackedge1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kMaxBackedges: i32 = 10;
        rt::local!(loop_inputs, [*mut Node; 11]);
        rt::local!(body, [*mut Node; 30]);
        // A single loop with {i} backedges.
        for i in 1..kMaxBackedges {
            rt::local!(t, LoopFinderTester);
            LoopFinderTester::ctor(
                t,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
            );
            let _t = rt::guard(t);
            let mut j: i32 = 0;
            while j <= i {
                *(loop_inputs as *mut *mut Node).offset(j as isize) = (*t).start;
                j += 1;
            }
            let loop_ = TFGraph::NewNode_i32(
                &raw mut (*t).graph,
                CommonOperatorBuilder::Loop(&raw mut (*t).common, 1 + i, &FeedbackSource::new()),
                1 + i,
                loop_inputs as *const *mut Node,
                false,
            );
            let cond = (*t).p0;
            let mut body_count: i32 = 0;
            let mut exit = loop_;
            for b in 0..i {
                let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::Branch(
                        &raw mut (*t).common,
                        branch_hint::kNone,
                        branch_semantics::kUnspecified,
                    ),
                    cond,
                    exit,
                );
                let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::IfTrue(&raw mut (*t).common),
                    branch,
                );
                let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    &raw mut (*t).graph,
                    CommonOperatorBuilder::IfFalse(&raw mut (*t).common),
                    branch,
                );
                exit = if_false;
                let v_1 = body_count;
                body_count = v_1.wrapping_add(1);
                *(body as *mut *mut Node).offset(v_1 as isize) = branch;
                let v_2 = body_count;
                body_count = v_2.wrapping_add(1);
                *(body as *mut *mut Node).offset(v_2 as isize) = if_true;
                if b != i - 1 {
                    let v_3 = body_count;
                    body_count = v_3.wrapping_add(1);
                    *(body as *mut *mut Node).offset(v_3 as isize) = if_false;
                }
                Node::ReplaceInput(loop_, 1 + b, if_true);
            }
            TFGraph::SetEnd(&raw mut (*t).graph, exit);
            let mut h: [*mut Node; 1] = [loop_];
            LoopFinderTester::CheckLoop(t, &raw mut h as *mut *mut Node, 1, body as *mut *mut Node, body_count);
        }
    }
}

pub static LoopAnalysisTest_LaMultipleBackedge1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaMultipleBackedge1_Test_test_info_() {
    *LoopAnalysisTest_LaMultipleBackedge1_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_bfcc);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"LaMultipleBackedge1".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_LoopAnalysisTest(),
                SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                    885,
                ),
                SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                    885,
                ),
                unique_ptr_bfcc::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaMultipleBackedge1_Test>>(
                        TestFactoryImpl::<LoopAnalysisTest_LaMultipleBackedge1_Test>::internal_new_bb9a8(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LoopAnalysisTest_LaMultipleBackedge1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaEdgeMatrix1_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaEdgeMatrix1_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix1_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix1_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix1_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix1_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix1_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaEdgeMatrix1_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaEdgeMatrix1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaEdgeMatrix1_Test_vtable {
        destroy: LoopAnalysisTest_LaEdgeMatrix1_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaEdgeMatrix1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaEdgeMatrix1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaEdgeMatrix1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaEdgeMatrix1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test various kinds of extra edges added to a simple loop.
        for i in 0..3i32 {
            for j in 0..3i32 {
                for k in 0..3i32 {
                    rt::local!(t, LoopFinderTester);
                    LoopFinderTester::ctor(
                        t,
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                        ),
                    );
                    let _t = rt::guard(t);
                    let p1 = MachineGraph::Int32Constant(&raw mut (*t).jsgraph.base, 11);
                    let p2 = MachineGraph::Int32Constant(&raw mut (*t).jsgraph.base, 22);
                    let p3 = MachineGraph::Int32Constant(&raw mut (*t).jsgraph.base, 33);
                    let loop_ = TFGraph::NewNode_Node_ptr_Node_ptr(
                        &raw mut (*t).graph,
                        CommonOperatorBuilder::Loop(&raw mut (*t).common, 2, &FeedbackSource::new()),
                        (*t).start,
                        (*t).start,
                    );
                    let phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        &raw mut (*t).graph,
                        CommonOperatorBuilder::Phi(&raw mut (*t).common, machine_representation::kWord32, 2),
                        (*t).one,
                        p1,
                        loop_,
                    );
                    let cond = TFGraph::NewNode_Node_ptr_Node_ptr(&raw mut (*t).graph, kIntAdd.p(), phi, p2);
                    let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                        &raw mut (*t).graph,
                        CommonOperatorBuilder::Branch(
                            &raw mut (*t).common,
                            branch_hint::kNone,
                            branch_semantics::kUnspecified,
                        ),
                        cond,
                        loop_,
                    );
                    let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        &raw mut (*t).graph,
                        CommonOperatorBuilder::IfTrue(&raw mut (*t).common),
                        branch,
                    );
                    let exit = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        &raw mut (*t).graph,
                        CommonOperatorBuilder::IfFalse(&raw mut (*t).common),
                        branch,
                    );
                    Node::ReplaceInput(loop_, 1, if_true);
                    let zero = TFGraph::NewNode(
                        &raw mut (*t).graph,
                        CommonOperatorBuilder::Int32Constant(&raw mut (*t).common, 0),
                    );
                    let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
                        &raw mut (*t).graph,
                        CommonOperatorBuilder::Return(&raw mut (*t).common, 1),
                        zero,
                        p3,
                        (*t).start,
                        exit,
                    );
                    TFGraph::SetEnd(&raw mut (*t).graph, ret_);
                    let mut choices: [*mut Node; 3] = [p1, phi, cond];
                    Node::ReplaceUses(p1, *(&raw mut choices as *mut *mut Node).offset(i as isize));
                    Node::ReplaceUses(p2, *(&raw mut choices as *mut *mut Node).offset(j as isize));
                    Node::ReplaceUses(p3, *(&raw mut choices as *mut *mut Node).offset(k as isize));
                    let mut header: [*mut Node; 2] = [loop_, phi];
                    let mut body: [*mut Node; 3] = [cond, branch, if_true];
                    LoopFinderTester::CheckLoop(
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

pub static LoopAnalysisTest_LaEdgeMatrix1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaEdgeMatrix1_Test_test_info_() {
    *LoopAnalysisTest_LaEdgeMatrix1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0246);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaEdgeMatrix1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                921,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                921,
            ),
            unique_ptr_0246::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaEdgeMatrix1_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaEdgeMatrix1_Test,
                    >::internal_new_9f49e(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaEdgeMatrix1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaEdgeMatrix2_0_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaEdgeMatrix2_0_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_0_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_0_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_0_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_0_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_0_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_0_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaEdgeMatrix2_0_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaEdgeMatrix2_0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaEdgeMatrix2_0_Test_vtable {
        destroy: LoopAnalysisTest_LaEdgeMatrix2_0_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaEdgeMatrix2_0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaEdgeMatrix2_0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaEdgeMatrix2_0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaEdgeMatrix2_0_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { LoopAnalysisTest::RunEdgeMatrix2(this as *mut LoopAnalysisTest, 0); }
}

pub static LoopAnalysisTest_LaEdgeMatrix2_0_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaEdgeMatrix2_0_Test_test_info_() {
    *LoopAnalysisTest_LaEdgeMatrix2_0_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6556);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaEdgeMatrix2_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                957,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                957,
            ),
            unique_ptr_6556::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaEdgeMatrix2_0_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaEdgeMatrix2_0_Test,
                    >::internal_new_36d79(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaEdgeMatrix2_0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaEdgeMatrix2_1_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaEdgeMatrix2_1_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_1_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_1_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_1_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_1_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_1_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaEdgeMatrix2_1_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaEdgeMatrix2_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaEdgeMatrix2_1_Test_vtable {
        destroy: LoopAnalysisTest_LaEdgeMatrix2_1_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaEdgeMatrix2_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaEdgeMatrix2_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaEdgeMatrix2_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaEdgeMatrix2_1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { LoopAnalysisTest::RunEdgeMatrix2(this as *mut LoopAnalysisTest, 1); }
}

pub static LoopAnalysisTest_LaEdgeMatrix2_1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaEdgeMatrix2_1_Test_test_info_() {
    *LoopAnalysisTest_LaEdgeMatrix2_1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a875);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaEdgeMatrix2_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                959,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                959,
            ),
            unique_ptr_a875::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaEdgeMatrix2_1_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaEdgeMatrix2_1_Test,
                    >::internal_new_643ce(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaEdgeMatrix2_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaEdgeMatrix2_2_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaEdgeMatrix2_2_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_2_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_2_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_2_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_2_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_2_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaEdgeMatrix2_2_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaEdgeMatrix2_2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaEdgeMatrix2_2_Test_vtable {
        destroy: LoopAnalysisTest_LaEdgeMatrix2_2_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaEdgeMatrix2_2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaEdgeMatrix2_2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaEdgeMatrix2_2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaEdgeMatrix2_2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { LoopAnalysisTest::RunEdgeMatrix2(this as *mut LoopAnalysisTest, 2); }
}

pub static LoopAnalysisTest_LaEdgeMatrix2_2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaEdgeMatrix2_2_Test_test_info_() {
    *LoopAnalysisTest_LaEdgeMatrix2_2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fbbe);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaEdgeMatrix2_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                961,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                961,
            ),
            unique_ptr_fbbe::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaEdgeMatrix2_2_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaEdgeMatrix2_2_Test,
                    >::internal_new_15213(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaEdgeMatrix2_2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaEdgeMatrix2_3_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaEdgeMatrix2_3_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_3_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_3_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_3_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_3_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_3_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaEdgeMatrix2_3_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaEdgeMatrix2_3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaEdgeMatrix2_3_Test_vtable {
        destroy: LoopAnalysisTest_LaEdgeMatrix2_3_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaEdgeMatrix2_3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaEdgeMatrix2_3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaEdgeMatrix2_3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaEdgeMatrix2_3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { LoopAnalysisTest::RunEdgeMatrix2(this as *mut LoopAnalysisTest, 3); }
}

pub static LoopAnalysisTest_LaEdgeMatrix2_3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaEdgeMatrix2_3_Test_test_info_() {
    *LoopAnalysisTest_LaEdgeMatrix2_3_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9114);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaEdgeMatrix2_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                963,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                963,
            ),
            unique_ptr_9114::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaEdgeMatrix2_3_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaEdgeMatrix2_3_Test,
                    >::internal_new_ca1de(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaEdgeMatrix2_3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaEdgeMatrix2_4_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaEdgeMatrix2_4_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_4_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_4_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_4_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_4_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_4_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix2_4_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaEdgeMatrix2_4_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaEdgeMatrix2_4_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaEdgeMatrix2_4_Test_vtable {
        destroy: LoopAnalysisTest_LaEdgeMatrix2_4_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaEdgeMatrix2_4_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaEdgeMatrix2_4_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaEdgeMatrix2_4_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaEdgeMatrix2_4_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { LoopAnalysisTest::RunEdgeMatrix2(this as *mut LoopAnalysisTest, 4); }
}

pub static LoopAnalysisTest_LaEdgeMatrix2_4_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaEdgeMatrix2_4_Test_test_info_() {
    *LoopAnalysisTest_LaEdgeMatrix2_4_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f08d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaEdgeMatrix2_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                965,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                965,
            ),
            unique_ptr_f08d::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaEdgeMatrix2_4_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaEdgeMatrix2_4_Test,
                    >::internal_new_59702(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaEdgeMatrix2_4_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

/// Test all possible legal triply-nested loops with conditions and phis.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaEdgeMatrix3_0_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaEdgeMatrix3_0_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_0_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_0_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_0_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_0_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_0_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_0_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaEdgeMatrix3_0_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaEdgeMatrix3_0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaEdgeMatrix3_0_Test_vtable {
        destroy: LoopAnalysisTest_LaEdgeMatrix3_0_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaEdgeMatrix3_0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaEdgeMatrix3_0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaEdgeMatrix3_0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaEdgeMatrix3_0_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test all possible legal triply-nested loops with conditions and phis.
    }

    pub unsafe fn TestBody(this: *mut Self) { LoopAnalysisTest::RunEdgeMatrix3_i(this as *mut LoopAnalysisTest, 0); }
}

pub static LoopAnalysisTest_LaEdgeMatrix3_0_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaEdgeMatrix3_0_Test_test_info_() {
    *LoopAnalysisTest_LaEdgeMatrix3_0_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f4ec_4f4ec);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaEdgeMatrix3_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                968,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                968,
            ),
            __Cr_unique_ptr_f4ec_4f4ec::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaEdgeMatrix3_0_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaEdgeMatrix3_0_Test,
                    >::internal_new_feada(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaEdgeMatrix3_0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaEdgeMatrix3_1_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaEdgeMatrix3_1_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_1_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_1_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_1_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_1_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_1_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaEdgeMatrix3_1_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaEdgeMatrix3_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaEdgeMatrix3_1_Test_vtable {
        destroy: LoopAnalysisTest_LaEdgeMatrix3_1_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaEdgeMatrix3_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaEdgeMatrix3_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaEdgeMatrix3_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaEdgeMatrix3_1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { LoopAnalysisTest::RunEdgeMatrix3_i(this as *mut LoopAnalysisTest, 1); }
}

pub static LoopAnalysisTest_LaEdgeMatrix3_1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaEdgeMatrix3_1_Test_test_info_() {
    *LoopAnalysisTest_LaEdgeMatrix3_1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6187);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaEdgeMatrix3_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                970,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                970,
            ),
            unique_ptr_6187::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaEdgeMatrix3_1_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaEdgeMatrix3_1_Test,
                    >::internal_new_4ecbb(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaEdgeMatrix3_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaEdgeMatrix3_2_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaEdgeMatrix3_2_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_2_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_2_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_2_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_2_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_2_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaEdgeMatrix3_2_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaEdgeMatrix3_2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaEdgeMatrix3_2_Test_vtable {
        destroy: LoopAnalysisTest_LaEdgeMatrix3_2_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaEdgeMatrix3_2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaEdgeMatrix3_2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaEdgeMatrix3_2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaEdgeMatrix3_2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { LoopAnalysisTest::RunEdgeMatrix3_i(this as *mut LoopAnalysisTest, 2); }
}

pub static LoopAnalysisTest_LaEdgeMatrix3_2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaEdgeMatrix3_2_Test_test_info_() {
    *LoopAnalysisTest_LaEdgeMatrix3_2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9bce);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaEdgeMatrix3_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                972,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                972,
            ),
            unique_ptr_9bce::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaEdgeMatrix3_2_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaEdgeMatrix3_2_Test,
                    >::internal_new_bf3f6(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaEdgeMatrix3_2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaEdgeMatrix3_3_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaEdgeMatrix3_3_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_3_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_3_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_3_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_3_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_3_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaEdgeMatrix3_3_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaEdgeMatrix3_3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaEdgeMatrix3_3_Test_vtable {
        destroy: LoopAnalysisTest_LaEdgeMatrix3_3_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaEdgeMatrix3_3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaEdgeMatrix3_3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaEdgeMatrix3_3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaEdgeMatrix3_3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { LoopAnalysisTest::RunEdgeMatrix3_i(this as *mut LoopAnalysisTest, 3); }
}

pub static LoopAnalysisTest_LaEdgeMatrix3_3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaEdgeMatrix3_3_Test_test_info_() {
    *LoopAnalysisTest_LaEdgeMatrix3_3_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5fde);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaEdgeMatrix3_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                974,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                974,
            ),
            unique_ptr_5fde::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaEdgeMatrix3_3_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaEdgeMatrix3_3_Test,
                    >::internal_new_4f905(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaEdgeMatrix3_3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaEdgeMatrix3_4_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaEdgeMatrix3_4_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_4_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_4_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_4_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_4_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_4_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_4_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaEdgeMatrix3_4_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaEdgeMatrix3_4_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaEdgeMatrix3_4_Test_vtable {
        destroy: LoopAnalysisTest_LaEdgeMatrix3_4_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaEdgeMatrix3_4_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaEdgeMatrix3_4_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaEdgeMatrix3_4_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaEdgeMatrix3_4_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { LoopAnalysisTest::RunEdgeMatrix3_i(this as *mut LoopAnalysisTest, 4); }
}

pub static LoopAnalysisTest_LaEdgeMatrix3_4_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaEdgeMatrix3_4_Test_test_info_() {
    *LoopAnalysisTest_LaEdgeMatrix3_4_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0282);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaEdgeMatrix3_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                976,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                976,
            ),
            unique_ptr_0282::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaEdgeMatrix3_4_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaEdgeMatrix3_4_Test,
                    >::internal_new_ebcde(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaEdgeMatrix3_4_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaEdgeMatrix3_5_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaEdgeMatrix3_5_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_5_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_5_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_5_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_5_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_5_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaEdgeMatrix3_5_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaEdgeMatrix3_5_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaEdgeMatrix3_5_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaEdgeMatrix3_5_Test_vtable {
        destroy: LoopAnalysisTest_LaEdgeMatrix3_5_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaEdgeMatrix3_5_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaEdgeMatrix3_5_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaEdgeMatrix3_5_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaEdgeMatrix3_5_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { LoopAnalysisTest::RunEdgeMatrix3_i(this as *mut LoopAnalysisTest, 5); }
}

pub static LoopAnalysisTest_LaEdgeMatrix3_5_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaEdgeMatrix3_5_Test_test_info_() {
    *LoopAnalysisTest_LaEdgeMatrix3_5_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8c9a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaEdgeMatrix3_5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                978,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                978,
            ),
            unique_ptr_8c9a::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaEdgeMatrix3_5_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaEdgeMatrix3_5_Test,
                    >::internal_new_7af35(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaEdgeMatrix3_5_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyChained_30_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyChained_30_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaManyChained_30_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaManyChained_30_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaManyChained_30_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaManyChained_30_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaManyChained_30_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaManyChained_30_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaManyChained_30_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaManyChained_30_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaManyChained_30_Test_vtable {
        destroy: LoopAnalysisTest_LaManyChained_30_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaManyChained_30_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaManyChained_30_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaManyChained_30_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaManyChained_30_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LoopAnalysisTest::RunManyChainedLoops_i(this as *mut LoopAnalysisTest, 30);
    }
}

pub static LoopAnalysisTest_LaManyChained_30_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaManyChained_30_Test_test_info_() {
    *LoopAnalysisTest_LaManyChained_30_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_b1d6);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"LaManyChained_30".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_LoopAnalysisTest(),
                SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                    980,
                ),
                SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                    980,
                ),
                unique_ptr_b1d6::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaManyChained_30_Test>>(
                        TestFactoryImpl::<LoopAnalysisTest_LaManyChained_30_Test>::internal_new_b6c31(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LoopAnalysisTest_LaManyChained_30_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyChained_31_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyChained_31_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaManyChained_31_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaManyChained_31_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaManyChained_31_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaManyChained_31_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaManyChained_31_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaManyChained_31_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaManyChained_31_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaManyChained_31_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaManyChained_31_Test_vtable {
        destroy: LoopAnalysisTest_LaManyChained_31_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaManyChained_31_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaManyChained_31_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaManyChained_31_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaManyChained_31_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LoopAnalysisTest::RunManyChainedLoops_i(this as *mut LoopAnalysisTest, 31);
    }
}

pub static LoopAnalysisTest_LaManyChained_31_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaManyChained_31_Test_test_info_() {
    *LoopAnalysisTest_LaManyChained_31_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_fe56_bfe56);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"LaManyChained_31".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_LoopAnalysisTest(),
                SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                    981,
                ),
                SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                    981,
                ),
                __Cr_unique_ptr_fe56_bfe56::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaManyChained_31_Test>>(
                        TestFactoryImpl::<LoopAnalysisTest_LaManyChained_31_Test>::internal_new_1e4d4(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LoopAnalysisTest_LaManyChained_31_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyChained_32_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyChained_32_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaManyChained_32_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaManyChained_32_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaManyChained_32_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaManyChained_32_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaManyChained_32_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaManyChained_32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaManyChained_32_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaManyChained_32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaManyChained_32_Test_vtable {
        destroy: LoopAnalysisTest_LaManyChained_32_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaManyChained_32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaManyChained_32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaManyChained_32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaManyChained_32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LoopAnalysisTest::RunManyChainedLoops_i(this as *mut LoopAnalysisTest, 32);
    }
}

pub static LoopAnalysisTest_LaManyChained_32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaManyChained_32_Test_test_info_() {
    *LoopAnalysisTest_LaManyChained_32_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_df3e);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"LaManyChained_32".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_LoopAnalysisTest(),
                SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                    982,
                ),
                SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                    982,
                ),
                unique_ptr_df3e::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaManyChained_32_Test>>(
                        TestFactoryImpl::<LoopAnalysisTest_LaManyChained_32_Test>::internal_new_c2bc9(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LoopAnalysisTest_LaManyChained_32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyChained_33_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyChained_33_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaManyChained_33_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaManyChained_33_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaManyChained_33_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaManyChained_33_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaManyChained_33_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaManyChained_33_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaManyChained_33_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaManyChained_33_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaManyChained_33_Test_vtable {
        destroy: LoopAnalysisTest_LaManyChained_33_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaManyChained_33_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaManyChained_33_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaManyChained_33_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaManyChained_33_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LoopAnalysisTest::RunManyChainedLoops_i(this as *mut LoopAnalysisTest, 33);
    }
}

pub static LoopAnalysisTest_LaManyChained_33_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaManyChained_33_Test_test_info_() {
    *LoopAnalysisTest_LaManyChained_33_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_8e2d);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"LaManyChained_33".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_LoopAnalysisTest(),
                SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                    983,
                ),
                SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                    983,
                ),
                unique_ptr_8e2d::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaManyChained_33_Test>>(
                        TestFactoryImpl::<LoopAnalysisTest_LaManyChained_33_Test>::internal_new_4e056(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LoopAnalysisTest_LaManyChained_33_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyChained_34_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyChained_34_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaManyChained_34_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaManyChained_34_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaManyChained_34_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaManyChained_34_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaManyChained_34_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaManyChained_34_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaManyChained_34_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaManyChained_34_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaManyChained_34_Test_vtable {
        destroy: LoopAnalysisTest_LaManyChained_34_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaManyChained_34_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaManyChained_34_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaManyChained_34_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaManyChained_34_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LoopAnalysisTest::RunManyChainedLoops_i(this as *mut LoopAnalysisTest, 34);
    }
}

pub static LoopAnalysisTest_LaManyChained_34_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaManyChained_34_Test_test_info_() {
    *LoopAnalysisTest_LaManyChained_34_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_d23d);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"LaManyChained_34".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_LoopAnalysisTest(),
                SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                    984,
                ),
                SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                    984,
                ),
                unique_ptr_d23d::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaManyChained_34_Test>>(
                        TestFactoryImpl::<LoopAnalysisTest_LaManyChained_34_Test>::internal_new_60bda(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LoopAnalysisTest_LaManyChained_34_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyChained_62_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyChained_62_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaManyChained_62_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaManyChained_62_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaManyChained_62_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaManyChained_62_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaManyChained_62_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaManyChained_62_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaManyChained_62_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaManyChained_62_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaManyChained_62_Test_vtable {
        destroy: LoopAnalysisTest_LaManyChained_62_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaManyChained_62_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaManyChained_62_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaManyChained_62_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaManyChained_62_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LoopAnalysisTest::RunManyChainedLoops_i(this as *mut LoopAnalysisTest, 62);
    }
}

pub static LoopAnalysisTest_LaManyChained_62_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaManyChained_62_Test_test_info_() {
    *LoopAnalysisTest_LaManyChained_62_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_d914);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"LaManyChained_62".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_LoopAnalysisTest(),
                SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                    985,
                ),
                SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                    985,
                ),
                unique_ptr_d914::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaManyChained_62_Test>>(
                        TestFactoryImpl::<LoopAnalysisTest_LaManyChained_62_Test>::internal_new_b72ac(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LoopAnalysisTest_LaManyChained_62_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyChained_63_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyChained_63_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaManyChained_63_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaManyChained_63_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaManyChained_63_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaManyChained_63_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaManyChained_63_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaManyChained_63_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaManyChained_63_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaManyChained_63_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaManyChained_63_Test_vtable {
        destroy: LoopAnalysisTest_LaManyChained_63_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaManyChained_63_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaManyChained_63_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaManyChained_63_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaManyChained_63_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LoopAnalysisTest::RunManyChainedLoops_i(this as *mut LoopAnalysisTest, 63);
    }
}

pub static LoopAnalysisTest_LaManyChained_63_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaManyChained_63_Test_test_info_() {
    *LoopAnalysisTest_LaManyChained_63_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_56d5);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"LaManyChained_63".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_LoopAnalysisTest(),
                SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                    986,
                ),
                SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                    986,
                ),
                unique_ptr_56d5::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaManyChained_63_Test>>(
                        TestFactoryImpl::<LoopAnalysisTest_LaManyChained_63_Test>::internal_new_a3cdc(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LoopAnalysisTest_LaManyChained_63_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyChained_64_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyChained_64_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaManyChained_64_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaManyChained_64_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaManyChained_64_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaManyChained_64_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaManyChained_64_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaManyChained_64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaManyChained_64_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaManyChained_64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaManyChained_64_Test_vtable {
        destroy: LoopAnalysisTest_LaManyChained_64_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaManyChained_64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaManyChained_64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaManyChained_64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaManyChained_64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LoopAnalysisTest::RunManyChainedLoops_i(this as *mut LoopAnalysisTest, 64);
    }
}

pub static LoopAnalysisTest_LaManyChained_64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaManyChained_64_Test_test_info_() {
    *LoopAnalysisTest_LaManyChained_64_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_dd24);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"LaManyChained_64".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_LoopAnalysisTest(),
                SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                    987,
                ),
                SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                    987,
                ),
                unique_ptr_dd24::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaManyChained_64_Test>>(
                        TestFactoryImpl::<LoopAnalysisTest_LaManyChained_64_Test>::internal_new_3372e(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LoopAnalysisTest_LaManyChained_64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyNested_30_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyNested_30_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaManyNested_30_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaManyNested_30_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaManyNested_30_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaManyNested_30_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaManyNested_30_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaManyNested_30_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaManyNested_30_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaManyNested_30_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaManyNested_30_Test_vtable {
        destroy: LoopAnalysisTest_LaManyNested_30_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaManyNested_30_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaManyNested_30_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaManyNested_30_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaManyNested_30_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LoopAnalysisTest::RunManyNestedLoops_i(this as *mut LoopAnalysisTest, 30);
    }
}

pub static LoopAnalysisTest_LaManyNested_30_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaManyNested_30_Test_test_info_() {
    *LoopAnalysisTest_LaManyNested_30_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_87f2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaManyNested_30".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                989,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                989,
            ),
            unique_ptr_87f2::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaManyNested_30_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaManyNested_30_Test,
                    >::internal_new_27984(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaManyNested_30_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyNested_31_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyNested_31_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaManyNested_31_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaManyNested_31_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaManyNested_31_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaManyNested_31_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaManyNested_31_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaManyNested_31_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaManyNested_31_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaManyNested_31_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaManyNested_31_Test_vtable {
        destroy: LoopAnalysisTest_LaManyNested_31_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaManyNested_31_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaManyNested_31_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaManyNested_31_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaManyNested_31_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LoopAnalysisTest::RunManyNestedLoops_i(this as *mut LoopAnalysisTest, 31);
    }
}

pub static LoopAnalysisTest_LaManyNested_31_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaManyNested_31_Test_test_info_() {
    *LoopAnalysisTest_LaManyNested_31_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f582);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaManyNested_31".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                990,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                990,
            ),
            unique_ptr_f582::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaManyNested_31_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaManyNested_31_Test,
                    >::internal_new_97bdb(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaManyNested_31_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyNested_32_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyNested_32_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaManyNested_32_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaManyNested_32_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaManyNested_32_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaManyNested_32_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaManyNested_32_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaManyNested_32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaManyNested_32_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaManyNested_32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaManyNested_32_Test_vtable {
        destroy: LoopAnalysisTest_LaManyNested_32_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaManyNested_32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaManyNested_32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaManyNested_32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaManyNested_32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LoopAnalysisTest::RunManyNestedLoops_i(this as *mut LoopAnalysisTest, 32);
    }
}

pub static LoopAnalysisTest_LaManyNested_32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaManyNested_32_Test_test_info_() {
    *LoopAnalysisTest_LaManyNested_32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3476);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaManyNested_32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                991,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                991,
            ),
            unique_ptr_3476::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaManyNested_32_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaManyNested_32_Test,
                    >::internal_new_1599c(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaManyNested_32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyNested_33_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyNested_33_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaManyNested_33_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaManyNested_33_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaManyNested_33_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaManyNested_33_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaManyNested_33_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaManyNested_33_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaManyNested_33_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaManyNested_33_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaManyNested_33_Test_vtable {
        destroy: LoopAnalysisTest_LaManyNested_33_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaManyNested_33_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaManyNested_33_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaManyNested_33_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaManyNested_33_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LoopAnalysisTest::RunManyNestedLoops_i(this as *mut LoopAnalysisTest, 33);
    }
}

pub static LoopAnalysisTest_LaManyNested_33_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaManyNested_33_Test_test_info_() {
    *LoopAnalysisTest_LaManyNested_33_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ce8f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaManyNested_33".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                992,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                992,
            ),
            unique_ptr_ce8f::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaManyNested_33_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaManyNested_33_Test,
                    >::internal_new_bd5d6(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaManyNested_33_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyNested_34_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyNested_34_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaManyNested_34_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaManyNested_34_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaManyNested_34_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaManyNested_34_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaManyNested_34_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaManyNested_34_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaManyNested_34_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaManyNested_34_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaManyNested_34_Test_vtable {
        destroy: LoopAnalysisTest_LaManyNested_34_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaManyNested_34_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaManyNested_34_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaManyNested_34_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaManyNested_34_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LoopAnalysisTest::RunManyNestedLoops_i(this as *mut LoopAnalysisTest, 34);
    }
}

pub static LoopAnalysisTest_LaManyNested_34_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaManyNested_34_Test_test_info_() {
    *LoopAnalysisTest_LaManyNested_34_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d930);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaManyNested_34".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                993,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                993,
            ),
            unique_ptr_d930::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaManyNested_34_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaManyNested_34_Test,
                    >::internal_new_9908b(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaManyNested_34_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyNested_62_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyNested_62_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaManyNested_62_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaManyNested_62_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaManyNested_62_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaManyNested_62_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaManyNested_62_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaManyNested_62_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaManyNested_62_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaManyNested_62_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaManyNested_62_Test_vtable {
        destroy: LoopAnalysisTest_LaManyNested_62_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaManyNested_62_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaManyNested_62_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaManyNested_62_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaManyNested_62_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LoopAnalysisTest::RunManyNestedLoops_i(this as *mut LoopAnalysisTest, 62);
    }
}

pub static LoopAnalysisTest_LaManyNested_62_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaManyNested_62_Test_test_info_() {
    *LoopAnalysisTest_LaManyNested_62_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_298b_6298b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaManyNested_62".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                994,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                994,
            ),
            __Cr_unique_ptr_298b_6298b::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaManyNested_62_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaManyNested_62_Test,
                    >::internal_new_21ee5(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaManyNested_62_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyNested_63_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyNested_63_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaManyNested_63_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaManyNested_63_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaManyNested_63_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaManyNested_63_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaManyNested_63_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaManyNested_63_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaManyNested_63_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaManyNested_63_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaManyNested_63_Test_vtable {
        destroy: LoopAnalysisTest_LaManyNested_63_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaManyNested_63_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaManyNested_63_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaManyNested_63_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaManyNested_63_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LoopAnalysisTest::RunManyNestedLoops_i(this as *mut LoopAnalysisTest, 63);
    }
}

pub static LoopAnalysisTest_LaManyNested_63_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaManyNested_63_Test_test_info_() {
    *LoopAnalysisTest_LaManyNested_63_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_546c_c4b974218753546c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaManyNested_63".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                995,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                995,
            ),
            __Cr_unique_ptr_546c_c4b974218753546c::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaManyNested_63_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaManyNested_63_Test,
                    >::internal_new_75c0f(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaManyNested_63_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyNested_64_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaManyNested_64_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaManyNested_64_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaManyNested_64_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaManyNested_64_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaManyNested_64_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaManyNested_64_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaManyNested_64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaManyNested_64_Test_VTABLE: rt::Const<(
    rt::VTable<LoopAnalysisTest_LaManyNested_64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaManyNested_64_Test_vtable {
        destroy: LoopAnalysisTest_LaManyNested_64_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaManyNested_64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaManyNested_64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaManyNested_64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaManyNested_64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LoopAnalysisTest::RunManyNestedLoops_i(this as *mut LoopAnalysisTest, 64);
    }
}

pub static LoopAnalysisTest_LaManyNested_64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaManyNested_64_Test_test_info_() {
    *LoopAnalysisTest_LaManyNested_64_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_25aa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaManyNested_64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                996,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                996,
            ),
            unique_ptr_25aa::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaManyNested_64_Test>>(TestFactoryImpl::<
                        LoopAnalysisTest_LaManyNested_64_Test,
                    >::internal_new_90c45(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaManyNested_64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaPhiTangle_Test {
    pub base: LoopAnalysisTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopAnalysisTest_LaPhiTangle_Test_vtable {
    pub destroy: unsafe fn(*mut LoopAnalysisTest_LaPhiTangle_Test),
    pub delete: unsafe fn(*mut LoopAnalysisTest_LaPhiTangle_Test),
    pub SetUp: unsafe fn(*mut LoopAnalysisTest_LaPhiTangle_Test),
    pub TearDown: unsafe fn(*mut LoopAnalysisTest_LaPhiTangle_Test),
    pub TestBody: unsafe fn(*mut LoopAnalysisTest_LaPhiTangle_Test),
    pub Setup: unsafe fn(*mut LoopAnalysisTest_LaPhiTangle_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopAnalysisTest_LaPhiTangle_Test_VTABLE: rt::Const<
    (rt::VTable<LoopAnalysisTest_LaPhiTangle_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopAnalysisTest_LaPhiTangle_Test_vtable {
        destroy: LoopAnalysisTest_LaPhiTangle_Test::dtor,
        delete: |p0| unsafe {
            LoopAnalysisTest_LaPhiTangle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopAnalysisTest_LaPhiTangle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopAnalysisTest_LaPhiTangle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopAnalysisTest::ctor(this as *mut LoopAnalysisTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopAnalysisTest_LaPhiTangle_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(t, LoopFinderTester);
        LoopFinderTester::ctor(
            t,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _t = rt::guard(t);
    }
}

pub static LoopAnalysisTest_LaPhiTangle_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopAnalysisTest_LaPhiTangle_Test_test_info_() {
    *LoopAnalysisTest_LaPhiTangle_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_164b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoopAnalysisTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LaPhiTangle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_LoopAnalysisTest(),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                998,
            ),
            SuiteApiResolver::<LoopAnalysisTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-analysis-unittest.cc".as_ptr(),
                998,
            ),
            unique_ptr_164b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoopAnalysisTest_LaPhiTangle_Test>>(TestFactoryImpl::<
                    LoopAnalysisTest_LaPhiTangle_Test,
                >::internal_new_6fe13(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopAnalysisTest_LaPhiTangle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopAnalysisTest::dtor(this as *mut LoopAnalysisTest); }
}
