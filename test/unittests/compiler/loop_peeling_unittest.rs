// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/loop-peeling-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_0dc2_d0dc2, __Cr_unique_ptr_5b1b_35b1b, __Cr_unique_ptr_8dbc_88dbc, __Cr_unique_ptr_8f67_98f67,
    __Cr_unique_ptr_9504_59504, __Cr_unique_ptr_ce46_86df020e50e0ce46, make_unique_T_712, unique_ptr_0ec1,
    unique_ptr_2f53, unique_ptr_561f, unique_ptr_c40f,
};
use crate::lib::__ostream::basic_ostream::op_shl_StdoutStream_AsRPO_0;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, machine_representation};
use crate::src::common::globals::branch_hint;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, branch_semantics};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::loop_analysis::{LoopFinder, LoopTree, LoopTree_Loop};
use crate::src::compiler::loop_peeling::{LoopPeeler, PeeledIteration};
use crate::src::compiler::machine_operator::{MachineOperatorBuilder, MachineOperatorBuilder_AlignmentRequirements};
use crate::src::compiler::node::Node;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_graph_visualizer::AsRPO;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::{
    IsBranch, IsIfFalse, IsIfTrue, IsInt32Add, IsInt32Constant, IsLoop, IsLoop_Matcher_Node_ptr_ref, IsMerge, IsPhi,
    IsPhi_Matcher_Node_ptr_ref, IsReturn,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AllOf_Matcher_Node_ptr_6464, MakePredicateFormatterFromMatcher_Matcher_Node_ptr,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_LoopPeelingTest;
use crate::test_::unittests::test_utils::{TestWithNativeContext, WithDefaultPlatformMixin, WithZoneMixin};
use crate::testing::gmock_support::{CaptureEq_Node_ptr, Capture_Node_ptr};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher_Matcher_Node_ptr, VariadicMatcher_AllOfMatcherImpl_b64e,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
    internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_3c793, internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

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
    pub machine_: MachineOperatorBuilder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTest_vtable {
    pub destroy: unsafe fn(*mut LoopPeelingTest),
    pub delete: unsafe fn(*mut LoopPeelingTest),
    pub SetUp: unsafe fn(*mut LoopPeelingTest),
    pub TearDown: unsafe fn(*mut LoopPeelingTest),
    pub TestBody: unsafe fn(*mut LoopPeelingTest),
    pub Setup: unsafe fn(*mut LoopPeelingTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopPeelingTest_VTABLE: rt::Const<(rt::VTable<LoopPeelingTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopPeelingTest_vtable {
        destroy: LoopPeelingTest::dtor,
        delete: |p0| unsafe {
            LoopPeelingTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopPeelingTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphTest::ctor(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) = &raw const LoopPeelingTest_VTABLE.0.0.slots as *const rt::Table;
        MachineOperatorBuilder::ctor(
            &raw mut (*this).machine_,
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphTest::dtor(this as *mut GraphTest); }

    #[inline]
    pub unsafe fn machine(this: *mut Self) -> *mut MachineOperatorBuilder { &raw mut (*this).machine_ }

    #[inline]
    pub unsafe fn GetLoopTree(this: *mut Self) -> *mut LoopTree {
        if (*v8_flags.p()).trace_turbo_graph.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                op_shl_StdoutStream_AsRPO_0(t_1.live(), &AsRPO::new(GraphTest::graph(this as *mut GraphTest)));
            }
        }
        rt::local!(zone, Zone);
        Zone::ctor(
            zone,
            Isolate::allocator(TestWithNativeContext::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const TestWithNativeContext,
            )),
            c"GetLoopTree".as_ptr(),
        );
        let _zone = rt::guard(zone);
        LoopFinder::BuildLoopTree(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
            zone,
        )
    }

    #[inline]
    pub unsafe fn PeelOne(this: *mut Self) -> *mut PeeledIteration {
        let loop_tree = Self::GetLoopTree(this);
        let loop_ = *ZoneVector::<*mut LoopTree_Loop>::op_index_const(LoopTree::outer_loops(loop_tree), 0);
        let mut peeler = LoopPeeler::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            loop_tree,
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            GraphTest::source_positions(this as *mut GraphTest),
            GraphTest::node_origins(this as *mut GraphTest),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LoopPeeler::CanPeel(&raw mut peeler, loop_)),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        75,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"peeler.CanPeel(loop)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        Self::Peel(this, peeler, loop_)
    }

    #[inline]
    pub unsafe fn Peel(this: *mut Self, mut peeler: LoopPeeler, loop_: *mut LoopTree_Loop) -> *mut PeeledIteration {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LoopPeeler::CanPeel(&raw mut peeler, loop_)),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        80,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"peeler.CanPeel(loop)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let peeled = LoopPeeler::Peel(&raw mut peeler, loop_);
        if (*v8_flags.p()).trace_turbo_graph.to_bool() {
            {
                rt::temp!(t_5, StdoutStream);
                StdoutStream::ctor(t_5.p());
                op_shl_StdoutStream_AsRPO_0(t_5.live(), &AsRPO::new(GraphTest::graph(this as *mut GraphTest)));
            }
        }
        peeled
    }

    #[inline]
    pub unsafe fn InsertReturn(this: *mut Self, val: *mut Node, effect: *mut Node, control: *mut Node) -> *mut Node {
        let zero = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Int32Constant(GraphTest::common(this as *mut GraphTest), 0),
        );
        let r = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Return(GraphTest::common(this as *mut GraphTest), 1),
            zero,
            val,
            effect,
            control,
        );
        TFGraph::SetEnd(GraphTest::graph(this as *mut GraphTest), r);
        r
    }

    #[inline]
    pub unsafe fn ExpectPeeled(this: *mut Self, node: *mut Node, iter: *mut PeeledIteration) -> *mut Node {
        let p = PeeledIteration::map(iter, node);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_3c793::<Node>(
                &raw mut gtest_ar,
                c"node".as_ptr(),
                c"p".as_ptr(),
                &raw const node,
                &raw const p,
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        p
    }

    #[inline]
    pub unsafe fn ExpectNotPeeled(this: *mut Self, node: *mut Node, iter: *mut PeeledIteration) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"node".as_ptr(),
                c"iter->map(node)".as_ptr(),
                &raw const node,
                &PeeledIteration::map(iter, node),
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn NewWhile(this: *mut Self, cond: *mut Node, mut control: *mut Node) -> While {
        if control.is_null() {
            control = GraphTest::start(this as *mut GraphTest);
        }
        let mut w = rt::room!(While);
        w.loop_ = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Loop(GraphTest::common(this as *mut GraphTest), 2, &FeedbackSource::new()),
            control,
            control,
        );
        w.branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Branch(
                GraphTest::common(this as *mut GraphTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            cond,
            w.loop_,
        );
        w.if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
            w.branch,
        );
        w.if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
            w.branch,
        );
        w.exit = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::LoopExit(GraphTest::common(this as *mut GraphTest)),
            w.if_false,
            w.loop_,
        );
        Node::ReplaceInput(w.loop_, 1, w.if_true);
        w
    }

    #[inline]
    pub unsafe fn Nest(this: *mut Self, a: *mut While, b: *mut While) {
        Node::ReplaceInput((*b).loop_, 1, (*a).exit);
        Node::ReplaceInput((*a).loop_, 0, (*b).if_true);
    }

    #[inline]
    pub unsafe fn NewPhi(this: *mut Self, w: *mut While, a: *mut Node, b: *mut Node) -> *mut Node {
        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Phi(GraphTest::common(this as *mut GraphTest), machine_representation::kTagged, 2),
            a,
            b,
            (*w).loop_,
        )
    }

    #[inline]
    pub unsafe fn NewBranch(this: *mut Self, cond: *mut Node, mut control: *mut Node) -> Branch {
        let mut b = rt::room!(Branch);
        if control.is_null() {
            control = GraphTest::start(this as *mut GraphTest);
        }
        b.branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Branch(
                GraphTest::common(this as *mut GraphTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            cond,
            control,
        );
        b.if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
            b.branch,
        );
        b.if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
            b.branch,
        );
        b
    }

    #[inline]
    pub unsafe fn NewCounter(this: *mut Self, w: *mut While, b: i32, k: i32) -> Counter {
        let mut c = rt::room!(Counter);
        c.base = GraphTest::Int32Constant(this as *mut GraphTest, b);
        c.inc = GraphTest::Int32Constant(this as *mut GraphTest, k);
        c.phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Phi(GraphTest::common(this as *mut GraphTest), machine_representation::kTagged, 2),
            c.base,
            c.base,
            (*w).loop_,
        );
        c.add = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(Self::machine(this)),
            c.phi,
            c.inc,
        );
        Node::ReplaceInput(c.phi, 1, c.add);
        c.exit_marker = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::LoopExitValue(
                GraphTest::common(this as *mut GraphTest),
                machine_representation::kTagged,
            ),
            c.phi,
            (*w).exit,
        );
        c
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTest_SimpleLoop_Test {
    pub base: LoopPeelingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTest_SimpleLoop_Test_vtable {
    pub destroy: unsafe fn(*mut LoopPeelingTest_SimpleLoop_Test),
    pub delete: unsafe fn(*mut LoopPeelingTest_SimpleLoop_Test),
    pub SetUp: unsafe fn(*mut LoopPeelingTest_SimpleLoop_Test),
    pub TearDown: unsafe fn(*mut LoopPeelingTest_SimpleLoop_Test),
    pub TestBody: unsafe fn(*mut LoopPeelingTest_SimpleLoop_Test),
    pub Setup: unsafe fn(*mut LoopPeelingTest_SimpleLoop_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopPeelingTest_SimpleLoop_Test_VTABLE: rt::Const<(rt::VTable<LoopPeelingTest_SimpleLoop_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoopPeelingTest_SimpleLoop_Test_vtable {
            destroy: LoopPeelingTest_SimpleLoop_Test::dtor,
            delete: |p0| unsafe {
                LoopPeelingTest_SimpleLoop_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LoopPeelingTest_SimpleLoop_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LoopPeelingTest_SimpleLoop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopPeelingTest::ctor(this as *mut LoopPeelingTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopPeelingTest_SimpleLoop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let w = LoopPeelingTest::NewWhile(this as *mut LoopPeelingTest, p0, std::ptr::null_mut::<Node>());
        let r = LoopPeelingTest::InsertReturn(
            this as *mut LoopPeelingTest,
            p0,
            GraphTest::start(this as *mut GraphTest),
            w.exit,
        );
        let peeled = LoopPeelingTest::PeelOne(this as *mut LoopPeelingTest);
        let br1 = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, w.branch, peeled);
        let if_true1 = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, w.if_true, peeled);
        let if_false1 = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, w.if_false, peeled);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_3, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_4, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_1.p(), {
                    IsBranch(
                        t_2.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_3.p(), p0);
                            t_3.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                t_4.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_4.live()
                        },
                    );
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_1.live(), c"br1".as_ptr(), &raw const br1);
            }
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        163,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_9, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_8, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_8.p(), {
                    IsIfTrue(t_9.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_10.p(), br1);
                        t_10.live()
                    });
                    t_9.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_8.live(), c"if_true1".as_ptr(), &raw const if_true1);
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_16, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_15, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_14, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                    IsIfFalse(t_15.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_16.p(), br1);
                        t_16.live()
                    });
                    t_15.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"if_false1".as_ptr(), &raw const if_false1);
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        165,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_22, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_23, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_21, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_20, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_20.p(), {
                    IsLoop(
                        t_21.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_22.p(), if_true1);
                            t_22.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_23.p(), w.if_true);
                            t_23.live()
                        },
                    );
                    t_21.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_20.live(), c"w.loop".as_ptr(), &raw const w.loop_);
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_29, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_30, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_32, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_33, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_31, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_28, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_27, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_27.p(), {
                    IsReturn(
                        t_28.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_29.p(), p0);
                            t_29.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                t_30.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_30.live()
                        },
                        {
                            IsMerge(
                                t_31.p(),
                                {
                                    Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_32.p(), w.if_false);
                                    t_32.live()
                                },
                                {
                                    Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_33.p(), if_false1);
                                    t_33.live()
                                },
                            );
                            t_31.live()
                        },
                    );
                    t_28.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_27.live(), c"r".as_ptr(), &raw const r);
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
    }
}

pub static LoopPeelingTest_SimpleLoop_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopPeelingTest_SimpleLoop_Test_test_info_() {
    *LoopPeelingTest_SimpleLoop_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8dbc_88dbc);
        string::ctor_0(t_1.p(), c"LoopPeelingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_LoopPeelingTest(),
            SuiteApiResolver::<LoopPeelingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                152,
            ),
            SuiteApiResolver::<LoopPeelingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                152,
            ),
            __Cr_unique_ptr_8dbc_88dbc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoopPeelingTest_SimpleLoop_Test>>(TestFactoryImpl::<
                    LoopPeelingTest_SimpleLoop_Test,
                >::internal_new_ae9b9(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopPeelingTest_SimpleLoop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopPeelingTest::dtor(this as *mut LoopPeelingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTest_SimpleLoopWithCounter_Test {
    pub base: LoopPeelingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTest_SimpleLoopWithCounter_Test_vtable {
    pub destroy: unsafe fn(*mut LoopPeelingTest_SimpleLoopWithCounter_Test),
    pub delete: unsafe fn(*mut LoopPeelingTest_SimpleLoopWithCounter_Test),
    pub SetUp: unsafe fn(*mut LoopPeelingTest_SimpleLoopWithCounter_Test),
    pub TearDown: unsafe fn(*mut LoopPeelingTest_SimpleLoopWithCounter_Test),
    pub TestBody: unsafe fn(*mut LoopPeelingTest_SimpleLoopWithCounter_Test),
    pub Setup: unsafe fn(*mut LoopPeelingTest_SimpleLoopWithCounter_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopPeelingTest_SimpleLoopWithCounter_Test_VTABLE: rt::Const<(
    rt::VTable<LoopPeelingTest_SimpleLoopWithCounter_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopPeelingTest_SimpleLoopWithCounter_Test_vtable {
        destroy: LoopPeelingTest_SimpleLoopWithCounter_Test::dtor,
        delete: |p0| unsafe {
            LoopPeelingTest_SimpleLoopWithCounter_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopPeelingTest_SimpleLoopWithCounter_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopPeelingTest_SimpleLoopWithCounter_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopPeelingTest::ctor(this as *mut LoopPeelingTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopPeelingTest_SimpleLoopWithCounter_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let mut w = LoopPeelingTest::NewWhile(this as *mut LoopPeelingTest, p0, std::ptr::null_mut::<Node>());
        let c = LoopPeelingTest::NewCounter(this as *mut LoopPeelingTest, &raw mut w, 0, 1);
        let r = LoopPeelingTest::InsertReturn(
            this as *mut LoopPeelingTest,
            c.exit_marker,
            GraphTest::start(this as *mut GraphTest),
            w.exit,
        );
        let peeled = LoopPeelingTest::PeelOne(this as *mut LoopPeelingTest);
        let br1 = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, w.branch, peeled);
        let if_true1 = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, w.if_true, peeled);
        let if_false1 = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, w.if_false, peeled);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_3, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_4, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_1.p(), {
                    IsBranch(
                        t_2.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_3.p(), p0);
                            t_3.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                t_4.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_4.live()
                        },
                    );
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_1.live(), c"br1".as_ptr(), &raw const br1);
            }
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_9, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_8, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_8.p(), {
                    IsIfTrue(t_9.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_10.p(), br1);
                        t_10.live()
                    });
                    t_9.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_8.live(), c"if_true1".as_ptr(), &raw const if_true1);
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_16, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_15, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_14, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                    IsIfFalse(t_15.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_16.p(), br1);
                        t_16.live()
                    });
                    t_15.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"if_false1".as_ptr(), &raw const if_false1);
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_22, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_23, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_21, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_20, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_20.p(), {
                    IsLoop(
                        t_21.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_22.p(), if_true1);
                            t_22.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_23.p(), w.if_true);
                            t_23.live()
                        },
                    );
                    t_21.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_20.live(), c"w.loop".as_ptr(), &raw const w.loop_);
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_29, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_30, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_28, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_27, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_27.p(), {
                    IsInt32Add(
                        t_28.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_29.p(), c.base);
                            t_29.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_30.p(), c.inc);
                            t_30.live()
                        },
                    );
                    t_28.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_27.live(), c"peeled->map(c.add)".as_ptr(), &PeeledIteration::map(peeled, c.add));
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_36, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_37, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_35, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_34, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_34.p(), {
                    IsMerge(
                        t_35.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_36.p(), w.if_false);
                            t_36.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_37.p(), if_false1);
                            t_37.live()
                        },
                    );
                    t_35.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_34.live(), c"w.exit".as_ptr(), &raw const w.exit);
            }
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        191,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_44, Matcher<MachineRepresentation, MachineRepresentation>);
                rt::temp!(t_45, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_46, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_47, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_43, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_48, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_49, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_42, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_41, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_41.p(), {
                    IsReturn(
                        t_42.p(),
                        {
                            IsPhi(
                                t_43.p(),
                                {
                                    Matcher::<MachineRepresentation, MachineRepresentation>::ctor_MachineRepresentation(
                                        t_44.p(),
                                        machine_representation::kTagged,
                                    );
                                    t_44.live()
                                },
                                {
                                    Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_45.p(), c.phi);
                                    t_45.live()
                                },
                                {
                                    Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_46.p(), c.base);
                                    t_46.live()
                                },
                                {
                                    Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_47.p(), w.exit);
                                    t_47.live()
                                },
                            );
                            t_43.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                t_48.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_48.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_49.p(), w.exit);
                            t_49.live()
                        },
                    );
                    t_42.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_41.live(), c"r".as_ptr(), &raw const r);
            }
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_50, Message);
                    rt::temp!(t_52, AssertHelper);
                    Message::ctor(t_50.p());
                    let a_51 = t_50.live() as *const Message;
                    AssertHelper::ctor(
                        t_52.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_52.live(), a_51);
                }
            }
        }
    }
}

pub static LoopPeelingTest_SimpleLoopWithCounter_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopPeelingTest_SimpleLoopWithCounter_Test_test_info_() {
    *LoopPeelingTest_SimpleLoopWithCounter_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c40f);
        string::ctor_0(t_1.p(), c"LoopPeelingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleLoopWithCounter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_LoopPeelingTest(),
            SuiteApiResolver::<LoopPeelingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                172,
            ),
            SuiteApiResolver::<LoopPeelingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                172,
            ),
            unique_ptr_c40f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoopPeelingTest_SimpleLoopWithCounter_Test>>(
                    TestFactoryImpl::<LoopPeelingTest_SimpleLoopWithCounter_Test>::internal_new_f6dde(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopPeelingTest_SimpleLoopWithCounter_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopPeelingTest::dtor(this as *mut LoopPeelingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTest_SimpleNestedLoopWithCounter_peel_outer_Test {
    pub base: LoopPeelingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTest_SimpleNestedLoopWithCounter_peel_outer_Test_vtable {
    pub destroy: unsafe fn(*mut LoopPeelingTest_SimpleNestedLoopWithCounter_peel_outer_Test),
    pub delete: unsafe fn(*mut LoopPeelingTest_SimpleNestedLoopWithCounter_peel_outer_Test),
    pub SetUp: unsafe fn(*mut LoopPeelingTest_SimpleNestedLoopWithCounter_peel_outer_Test),
    pub TearDown: unsafe fn(*mut LoopPeelingTest_SimpleNestedLoopWithCounter_peel_outer_Test),
    pub TestBody: unsafe fn(*mut LoopPeelingTest_SimpleNestedLoopWithCounter_peel_outer_Test),
    pub Setup: unsafe fn(
        *mut LoopPeelingTest_SimpleNestedLoopWithCounter_peel_outer_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopPeelingTest_SimpleNestedLoopWithCounter_peel_outer_Test_VTABLE: rt::Const<(
    rt::VTable<LoopPeelingTest_SimpleNestedLoopWithCounter_peel_outer_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopPeelingTest_SimpleNestedLoopWithCounter_peel_outer_Test_vtable {
        destroy: LoopPeelingTest_SimpleNestedLoopWithCounter_peel_outer_Test::dtor,
        delete: |p0| unsafe {
            LoopPeelingTest_SimpleNestedLoopWithCounter_peel_outer_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopPeelingTest_SimpleNestedLoopWithCounter_peel_outer_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopPeelingTest_SimpleNestedLoopWithCounter_peel_outer_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopPeelingTest::ctor(this as *mut LoopPeelingTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopPeelingTest_SimpleNestedLoopWithCounter_peel_outer_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let mut outer = LoopPeelingTest::NewWhile(this as *mut LoopPeelingTest, p0, std::ptr::null_mut::<Node>());
        let mut inner = LoopPeelingTest::NewWhile(this as *mut LoopPeelingTest, p0, std::ptr::null_mut::<Node>());
        LoopPeelingTest::Nest(this as *mut LoopPeelingTest, &raw mut inner, &raw mut outer);
        let c = LoopPeelingTest::NewCounter(this as *mut LoopPeelingTest, &raw mut outer, 0, 1);
        let r = LoopPeelingTest::InsertReturn(
            this as *mut LoopPeelingTest,
            c.exit_marker,
            GraphTest::start(this as *mut GraphTest),
            outer.exit,
        );
        let peeled = LoopPeelingTest::PeelOne(this as *mut LoopPeelingTest);
        let bro = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, outer.branch, peeled);
        let if_trueo = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, outer.if_true, peeled);
        let if_falseo = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, outer.if_false, peeled);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_3, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_4, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_1.p(), {
                    IsBranch(
                        t_2.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_3.p(), p0);
                            t_3.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                t_4.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_4.live()
                        },
                    );
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_1.live(), c"bro".as_ptr(), &raw const bro);
            }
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        213,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_9, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_8, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_8.p(), {
                    IsIfTrue(t_9.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_10.p(), bro);
                        t_10.live()
                    });
                    t_9.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_8.live(), c"if_trueo".as_ptr(), &raw const if_trueo);
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        214,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_16, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_15, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_14, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                    IsIfFalse(t_15.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_16.p(), bro);
                        t_16.live()
                    });
                    t_15.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"if_falseo".as_ptr(), &raw const if_falseo);
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        215,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        let bri = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, inner.branch, peeled);
        let if_truei = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, inner.if_true, peeled);
        let if_falsei = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, inner.if_false, peeled);
        let exiti = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, inner.exit, peeled);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_22, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_23, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_21, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_20, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_20.p(), {
                    IsBranch(
                        t_21.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_22.p(), p0);
                            t_22.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                t_23.p(),
                                LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, inner.loop_, peeled),
                            );
                            t_23.live()
                        },
                    );
                    t_21.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_20.live(), c"bri".as_ptr(), &raw const bri);
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_29, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_28, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_27, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_27.p(), {
                    IsIfTrue(t_28.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_29.p(), bri);
                        t_29.live()
                    });
                    t_28.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_27.live(), c"if_truei".as_ptr(), &raw const if_truei);
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        223,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_35, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_34, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_33, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_33.p(), {
                    IsIfFalse(t_34.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_35.p(), bri);
                        t_35.live()
                    });
                    t_34.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_33.live(), c"if_falsei".as_ptr(), &raw const if_falsei);
            }
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        224,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_41, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_42, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_40, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_39, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_39.p(), {
                    IsLoop(
                        t_40.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_41.p(), exiti);
                            t_41.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_42.p(), inner.exit);
                            t_42.live()
                        },
                    );
                    t_40.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_39.live(), c"outer.loop".as_ptr(), &raw const outer.loop_);
            }
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        226,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_48, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_49, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_47, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_46, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_46.p(), {
                    IsInt32Add(
                        t_47.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_48.p(), c.base);
                            t_48.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_49.p(), c.inc);
                            t_49.live()
                        },
                    );
                    t_47.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_46.live(), c"peeled->map(c.add)".as_ptr(), &PeeledIteration::map(peeled, c.add));
            }
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_50, Message);
                    rt::temp!(t_52, AssertHelper);
                    Message::ctor(t_50.p());
                    let a_51 = t_50.live() as *const Message;
                    AssertHelper::ctor(
                        t_52.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        227,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_52.live(), a_51);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_55, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_56, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_54, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_53, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_53.p(), {
                    IsMerge(
                        t_54.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_55.p(), outer.if_false);
                            t_55.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_56.p(), if_falseo);
                            t_56.live()
                        },
                    );
                    t_54.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_53.live(), c"outer.exit".as_ptr(), &raw const outer.exit);
            }
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        230,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_63, Matcher<MachineRepresentation, MachineRepresentation>);
                rt::temp!(t_64, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_65, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_66, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_62, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_67, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_68, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_61, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_60, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_60.p(), {
                    IsReturn(
                        t_61.p(),
                        {
                            IsPhi(
                                t_62.p(),
                                {
                                    Matcher::<MachineRepresentation, MachineRepresentation>::ctor_MachineRepresentation(
                                        t_63.p(),
                                        machine_representation::kTagged,
                                    );
                                    t_63.live()
                                },
                                {
                                    Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_64.p(), c.phi);
                                    t_64.live()
                                },
                                {
                                    Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_65.p(), c.base);
                                    t_65.live()
                                },
                                {
                                    Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_66.p(), outer.exit);
                                    t_66.live()
                                },
                            );
                            t_62.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                t_67.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_67.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_68.p(), outer.exit);
                            t_68.live()
                        },
                    );
                    t_61.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_60.live(), c"r".as_ptr(), &raw const r);
            }
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_69, Message);
                    rt::temp!(t_71, AssertHelper);
                    Message::ctor(t_69.p());
                    let a_70 = t_69.live() as *const Message;
                    AssertHelper::ctor(
                        t_71.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        233,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_71.live(), a_70);
                }
            }
        }
    }
}

pub static LoopPeelingTest_SimpleNestedLoopWithCounter_peel_outer_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LoopPeelingTest_SimpleNestedLoopWithCounter_peel_outer_Test_test_info_() {
    *LoopPeelingTest_SimpleNestedLoopWithCounter_peel_outer_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0dc2_d0dc2);
        string::ctor_0(t_1.p(), c"LoopPeelingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleNestedLoopWithCounter_peel_outer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_LoopPeelingTest(),
            SuiteApiResolver::<LoopPeelingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                198,
            ),
            SuiteApiResolver::<LoopPeelingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                198,
            ),
            __Cr_unique_ptr_0dc2_d0dc2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LoopPeelingTest_SimpleNestedLoopWithCounter_peel_outer_Test>,
                >(TestFactoryImpl::<
                    LoopPeelingTest_SimpleNestedLoopWithCounter_peel_outer_Test,
                >::internal_new_cc05b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopPeelingTest_SimpleNestedLoopWithCounter_peel_outer_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopPeelingTest::dtor(this as *mut LoopPeelingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTest_SimpleNestedLoopWithCounter_peel_inner_Test {
    pub base: LoopPeelingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTest_SimpleNestedLoopWithCounter_peel_inner_Test_vtable {
    pub destroy: unsafe fn(*mut LoopPeelingTest_SimpleNestedLoopWithCounter_peel_inner_Test),
    pub delete: unsafe fn(*mut LoopPeelingTest_SimpleNestedLoopWithCounter_peel_inner_Test),
    pub SetUp: unsafe fn(*mut LoopPeelingTest_SimpleNestedLoopWithCounter_peel_inner_Test),
    pub TearDown: unsafe fn(*mut LoopPeelingTest_SimpleNestedLoopWithCounter_peel_inner_Test),
    pub TestBody: unsafe fn(*mut LoopPeelingTest_SimpleNestedLoopWithCounter_peel_inner_Test),
    pub Setup: unsafe fn(
        *mut LoopPeelingTest_SimpleNestedLoopWithCounter_peel_inner_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopPeelingTest_SimpleNestedLoopWithCounter_peel_inner_Test_VTABLE: rt::Const<(
    rt::VTable<LoopPeelingTest_SimpleNestedLoopWithCounter_peel_inner_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopPeelingTest_SimpleNestedLoopWithCounter_peel_inner_Test_vtable {
        destroy: LoopPeelingTest_SimpleNestedLoopWithCounter_peel_inner_Test::dtor,
        delete: |p0| unsafe {
            LoopPeelingTest_SimpleNestedLoopWithCounter_peel_inner_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopPeelingTest_SimpleNestedLoopWithCounter_peel_inner_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopPeelingTest_SimpleNestedLoopWithCounter_peel_inner_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopPeelingTest::ctor(this as *mut LoopPeelingTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopPeelingTest_SimpleNestedLoopWithCounter_peel_inner_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let mut outer = LoopPeelingTest::NewWhile(this as *mut LoopPeelingTest, p0, std::ptr::null_mut::<Node>());
        let mut inner = LoopPeelingTest::NewWhile(this as *mut LoopPeelingTest, p0, std::ptr::null_mut::<Node>());
        LoopPeelingTest::Nest(this as *mut LoopPeelingTest, &raw mut inner, &raw mut outer);
        let c = LoopPeelingTest::NewCounter(this as *mut LoopPeelingTest, &raw mut outer, 0, 1);
        let r = LoopPeelingTest::InsertReturn(
            this as *mut LoopPeelingTest,
            c.exit_marker,
            GraphTest::start(this as *mut GraphTest),
            outer.exit,
        );
        let loop_tree = LoopPeelingTest::GetLoopTree(this as *mut LoopPeelingTest);
        let loop_ = LoopTree::ContainingLoop(loop_tree, inner.loop_);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79::<LoopTree_Loop>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"loop".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const loop_,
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"loop->depth()".as_ptr(),
                &1,
                &LoopTree_Loop::depth(loop_),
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        249,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let peeler = LoopPeeler::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            loop_tree,
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            GraphTest::source_positions(this as *mut GraphTest),
            GraphTest::node_origins(this as *mut GraphTest),
        );
        let peeled = LoopPeelingTest::Peel(this as *mut LoopPeelingTest, peeler, loop_);
        LoopPeelingTest::ExpectNotPeeled(this as *mut LoopPeelingTest, outer.loop_, peeled);
        LoopPeelingTest::ExpectNotPeeled(this as *mut LoopPeelingTest, outer.branch, peeled);
        LoopPeelingTest::ExpectNotPeeled(this as *mut LoopPeelingTest, outer.if_true, peeled);
        LoopPeelingTest::ExpectNotPeeled(this as *mut LoopPeelingTest, outer.if_false, peeled);
        LoopPeelingTest::ExpectNotPeeled(this as *mut LoopPeelingTest, outer.exit, peeled);
        let bri = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, inner.branch, peeled);
        let if_truei = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, inner.if_true, peeled);
        let if_falsei = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, inner.if_false, peeled);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_9, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_10, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_8, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_7, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_7.p(), {
                    IsBranch(
                        t_8.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_9.p(), p0);
                            t_9.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                t_10.p(),
                                LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, inner.loop_, peeled),
                            );
                            t_10.live()
                        },
                    );
                    t_8.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_7.live(), c"bri".as_ptr(), &raw const bri);
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        265,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_16, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_15, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_14, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                    IsIfTrue(t_15.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_16.p(), bri);
                        t_16.live()
                    });
                    t_15.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"if_truei".as_ptr(), &raw const if_truei);
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        266,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_22, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_21, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_20, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_20.p(), {
                    IsIfFalse(t_21.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_22.p(), bri);
                        t_22.live()
                    });
                    t_21.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_20.live(), c"if_falsei".as_ptr(), &raw const if_falsei);
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        267,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_28, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_29, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_27, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_26, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_26.p(), {
                    IsMerge(
                        t_27.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_28.p(), inner.if_false);
                            t_28.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_29.p(), if_falsei);
                            t_29.live()
                        },
                    );
                    t_27.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_26.live(), c"inner.exit".as_ptr(), &raw const inner.exit);
            }
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        269,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_35, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_36, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_34, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_33, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_33.p(), {
                    IsLoop(
                        t_34.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                t_35.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_35.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_36.p(), inner.exit);
                            t_36.live()
                        },
                    );
                    t_34.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_33.live(), c"outer.loop".as_ptr(), &raw const outer.loop_);
            }
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        270,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        LoopPeelingTest::ExpectNotPeeled(this as *mut LoopPeelingTest, c.add, peeled);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_42, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_43, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_44, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_41, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_40, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_40.p(), {
                    IsReturn(
                        t_41.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_42.p(), c.exit_marker);
                            t_42.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                t_43.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_43.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_44.p(), outer.exit);
                            t_44.live()
                        },
                    );
                    t_41.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_40.live(), c"r".as_ptr(), &raw const r);
            }
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        273,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
    }
}

pub static LoopPeelingTest_SimpleNestedLoopWithCounter_peel_inner_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LoopPeelingTest_SimpleNestedLoopWithCounter_peel_inner_Test_test_info_() {
    *LoopPeelingTest_SimpleNestedLoopWithCounter_peel_inner_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2f53);
        string::ctor_0(t_1.p(), c"LoopPeelingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleNestedLoopWithCounter_peel_inner".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_LoopPeelingTest(),
            SuiteApiResolver::<LoopPeelingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                237,
            ),
            SuiteApiResolver::<LoopPeelingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                237,
            ),
            unique_ptr_2f53::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LoopPeelingTest_SimpleNestedLoopWithCounter_peel_inner_Test>,
                >(TestFactoryImpl::<
                    LoopPeelingTest_SimpleNestedLoopWithCounter_peel_inner_Test,
                >::internal_new_eb3fa());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopPeelingTest_SimpleNestedLoopWithCounter_peel_inner_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopPeelingTest::dtor(this as *mut LoopPeelingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTest_SimpleInnerCounter_peel_inner_Test {
    pub base: LoopPeelingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTest_SimpleInnerCounter_peel_inner_Test_vtable {
    pub destroy: unsafe fn(*mut LoopPeelingTest_SimpleInnerCounter_peel_inner_Test),
    pub delete: unsafe fn(*mut LoopPeelingTest_SimpleInnerCounter_peel_inner_Test),
    pub SetUp: unsafe fn(*mut LoopPeelingTest_SimpleInnerCounter_peel_inner_Test),
    pub TearDown: unsafe fn(*mut LoopPeelingTest_SimpleInnerCounter_peel_inner_Test),
    pub TestBody: unsafe fn(*mut LoopPeelingTest_SimpleInnerCounter_peel_inner_Test),
    pub Setup:
        unsafe fn(*mut LoopPeelingTest_SimpleInnerCounter_peel_inner_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopPeelingTest_SimpleInnerCounter_peel_inner_Test_VTABLE: rt::Const<(
    rt::VTable<LoopPeelingTest_SimpleInnerCounter_peel_inner_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopPeelingTest_SimpleInnerCounter_peel_inner_Test_vtable {
        destroy: LoopPeelingTest_SimpleInnerCounter_peel_inner_Test::dtor,
        delete: |p0| unsafe {
            LoopPeelingTest_SimpleInnerCounter_peel_inner_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopPeelingTest_SimpleInnerCounter_peel_inner_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopPeelingTest_SimpleInnerCounter_peel_inner_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopPeelingTest::ctor(this as *mut LoopPeelingTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopPeelingTest_SimpleInnerCounter_peel_inner_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let mut outer = LoopPeelingTest::NewWhile(this as *mut LoopPeelingTest, p0, std::ptr::null_mut::<Node>());
        let mut inner = LoopPeelingTest::NewWhile(this as *mut LoopPeelingTest, p0, std::ptr::null_mut::<Node>());
        LoopPeelingTest::Nest(this as *mut LoopPeelingTest, &raw mut inner, &raw mut outer);
        let c = LoopPeelingTest::NewCounter(this as *mut LoopPeelingTest, &raw mut inner, 0, 1);
        let phi = LoopPeelingTest::NewPhi(
            this as *mut LoopPeelingTest,
            &raw mut outer,
            GraphTest::Int32Constant(this as *mut GraphTest, 11),
            c.exit_marker,
        );
        let r = LoopPeelingTest::InsertReturn(
            this as *mut LoopPeelingTest,
            phi,
            GraphTest::start(this as *mut GraphTest),
            outer.exit,
        );
        let loop_tree = LoopPeelingTest::GetLoopTree(this as *mut LoopPeelingTest);
        let loop_ = LoopTree::ContainingLoop(loop_tree, inner.loop_);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79::<LoopTree_Loop>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"loop".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const loop_,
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        289,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"loop->depth()".as_ptr(),
                &1,
                &LoopTree_Loop::depth(loop_),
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        290,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let peeler = LoopPeeler::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            loop_tree,
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            GraphTest::source_positions(this as *mut GraphTest),
            GraphTest::node_origins(this as *mut GraphTest),
        );
        let peeled = LoopPeelingTest::Peel(this as *mut LoopPeelingTest, peeler, loop_);
        LoopPeelingTest::ExpectNotPeeled(this as *mut LoopPeelingTest, outer.loop_, peeled);
        LoopPeelingTest::ExpectNotPeeled(this as *mut LoopPeelingTest, outer.branch, peeled);
        LoopPeelingTest::ExpectNotPeeled(this as *mut LoopPeelingTest, outer.if_true, peeled);
        LoopPeelingTest::ExpectNotPeeled(this as *mut LoopPeelingTest, outer.if_false, peeled);
        LoopPeelingTest::ExpectNotPeeled(this as *mut LoopPeelingTest, outer.exit, peeled);
        let bri = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, inner.branch, peeled);
        let if_truei = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, inner.if_true, peeled);
        let if_falsei = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, inner.if_false, peeled);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_9, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_10, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_8, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_7, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_7.p(), {
                    IsBranch(
                        t_8.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_9.p(), p0);
                            t_9.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                t_10.p(),
                                LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, inner.loop_, peeled),
                            );
                            t_10.live()
                        },
                    );
                    t_8.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_7.live(), c"bri".as_ptr(), &raw const bri);
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        306,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_16, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_15, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_14, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                    IsIfTrue(t_15.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_16.p(), bri);
                        t_16.live()
                    });
                    t_15.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"if_truei".as_ptr(), &raw const if_truei);
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        307,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_22, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_21, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_20, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_20.p(), {
                    IsIfFalse(t_21.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_22.p(), bri);
                        t_22.live()
                    });
                    t_21.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_20.live(), c"if_falsei".as_ptr(), &raw const if_falsei);
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        308,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_28, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_29, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_27, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_26, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_26.p(), {
                    IsMerge(
                        t_27.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_28.p(), inner.if_false);
                            t_28.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_29.p(), if_falsei);
                            t_29.live()
                        },
                    );
                    t_27.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_26.live(), c"inner.exit".as_ptr(), &raw const inner.exit);
            }
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        310,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_35, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_36, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_34, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_33, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_33.p(), {
                    IsLoop(
                        t_34.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                t_35.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_35.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_36.p(), inner.exit);
                            t_36.live()
                        },
                    );
                    t_34.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_33.live(), c"outer.loop".as_ptr(), &raw const outer.loop_);
            }
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        311,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_42, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_43, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_41, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_40, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_40.p(), {
                    IsInt32Add(
                        t_41.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_42.p(), c.base);
                            t_42.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_43.p(), c.inc);
                            t_43.live()
                        },
                    );
                    t_41.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_40.live(), c"peeled->map(c.add)".as_ptr(), &PeeledIteration::map(peeled, c.add));
            }
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_44, Message);
                    rt::temp!(t_46, AssertHelper);
                    Message::ctor(t_44.p());
                    let a_45 = t_44.live() as *const Message;
                    AssertHelper::ctor(
                        t_46.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        312,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_46.live(), a_45);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_49, Matcher<MachineRepresentation, MachineRepresentation>);
                rt::temp!(t_50, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_51, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_52, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_48, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_47, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_47.p(), {
                    IsPhi(
                        t_48.p(),
                        {
                            Matcher::<MachineRepresentation, MachineRepresentation>::ctor_MachineRepresentation(
                                t_49.p(),
                                machine_representation::kTagged,
                            );
                            t_49.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_50.p(), c.phi);
                            t_50.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_51.p(), c.base);
                            t_51.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_52.p(), inner.exit);
                            t_52.live()
                        },
                    );
                    t_48.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_47.live(), c"c.exit_marker".as_ptr(), &raw const c.exit_marker);
            }
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        315,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_58, Matcher<MachineRepresentation, MachineRepresentation>);
                rt::temp!(t_60, Matcher_i32);
                rt::temp!(t_59, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_61, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_62, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_57, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_56, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_56.p(), {
                    IsPhi(
                        t_57.p(),
                        {
                            Matcher::<MachineRepresentation, MachineRepresentation>::ctor_MachineRepresentation(
                                t_58.p(),
                                machine_representation::kTagged,
                            );
                            t_58.live()
                        },
                        {
                            IsInt32Constant(t_59.p(), {
                                Matcher_i32::ctor(t_60.p(), 11);
                                t_60.live()
                            });
                            t_59.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_61.p(), c.exit_marker);
                            t_61.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_62.p(), outer.loop_);
                            t_62.live()
                        },
                    );
                    t_57.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_56.live(), c"phi".as_ptr(), &raw const phi);
            }
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_63, Message);
                    rt::temp!(t_65, AssertHelper);
                    Message::ctor(t_63.p());
                    let a_64 = t_63.live() as *const Message;
                    AssertHelper::ctor(
                        t_65.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_65.live(), a_64);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_68, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_69, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_70, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_67, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_66, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_66.p(), {
                    IsReturn(
                        t_67.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_68.p(), phi);
                            t_68.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                t_69.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_69.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_70.p(), outer.exit);
                            t_70.live()
                        },
                    );
                    t_67.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_66.live(), c"r".as_ptr(), &raw const r);
            }
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_71, Message);
                    rt::temp!(t_73, AssertHelper);
                    Message::ctor(t_71.p());
                    let a_72 = t_71.live() as *const Message;
                    AssertHelper::ctor(
                        t_73.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        320,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_73.live(), a_72);
                }
            }
        }
    }
}

pub static LoopPeelingTest_SimpleInnerCounter_peel_inner_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopPeelingTest_SimpleInnerCounter_peel_inner_Test_test_info_() {
    *LoopPeelingTest_SimpleInnerCounter_peel_inner_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ce46_86df020e50e0ce46);
        string::ctor_0(t_1.p(), c"LoopPeelingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleInnerCounter_peel_inner".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_LoopPeelingTest(),
            SuiteApiResolver::<LoopPeelingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                277,
            ),
            SuiteApiResolver::<LoopPeelingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                277,
            ),
            __Cr_unique_ptr_ce46_86df020e50e0ce46::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoopPeelingTest_SimpleInnerCounter_peel_inner_Test>>(
                    TestFactoryImpl::<LoopPeelingTest_SimpleInnerCounter_peel_inner_Test>::internal_new_d1661(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopPeelingTest_SimpleInnerCounter_peel_inner_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopPeelingTest::dtor(this as *mut LoopPeelingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTest_TwoBackedgeLoop_Test {
    pub base: LoopPeelingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTest_TwoBackedgeLoop_Test_vtable {
    pub destroy: unsafe fn(*mut LoopPeelingTest_TwoBackedgeLoop_Test),
    pub delete: unsafe fn(*mut LoopPeelingTest_TwoBackedgeLoop_Test),
    pub SetUp: unsafe fn(*mut LoopPeelingTest_TwoBackedgeLoop_Test),
    pub TearDown: unsafe fn(*mut LoopPeelingTest_TwoBackedgeLoop_Test),
    pub TestBody: unsafe fn(*mut LoopPeelingTest_TwoBackedgeLoop_Test),
    pub Setup: unsafe fn(*mut LoopPeelingTest_TwoBackedgeLoop_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopPeelingTest_TwoBackedgeLoop_Test_VTABLE: rt::Const<(
    rt::VTable<LoopPeelingTest_TwoBackedgeLoop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopPeelingTest_TwoBackedgeLoop_Test_vtable {
        destroy: LoopPeelingTest_TwoBackedgeLoop_Test::dtor,
        delete: |p0| unsafe {
            LoopPeelingTest_TwoBackedgeLoop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopPeelingTest_TwoBackedgeLoop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopPeelingTest_TwoBackedgeLoop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopPeelingTest::ctor(this as *mut LoopPeelingTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopPeelingTest_TwoBackedgeLoop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let loop_ = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Loop(GraphTest::common(this as *mut GraphTest), 3, &FeedbackSource::new()),
            GraphTest::start(this as *mut GraphTest),
            GraphTest::start(this as *mut GraphTest),
            GraphTest::start(this as *mut GraphTest),
        );
        let b1 = LoopPeelingTest::NewBranch(this as *mut LoopPeelingTest, p0, loop_);
        let b2 = LoopPeelingTest::NewBranch(this as *mut LoopPeelingTest, p0, b1.if_true);
        Node::ReplaceInput(loop_, 1, b2.if_true);
        Node::ReplaceInput(loop_, 2, b2.if_false);
        let exit = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::LoopExit(GraphTest::common(this as *mut GraphTest)),
            b1.if_false,
            loop_,
        );
        let r = LoopPeelingTest::InsertReturn(
            this as *mut LoopPeelingTest,
            p0,
            GraphTest::start(this as *mut GraphTest),
            exit,
        );
        let peeled = LoopPeelingTest::PeelOne(this as *mut LoopPeelingTest);
        let b1b = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b1.branch, peeled);
        let b1t = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b1.if_true, peeled);
        let b1f = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b1.if_false, peeled);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_3, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_4, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_1.p(), {
                    IsBranch(
                        t_2.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_3.p(), p0);
                            t_3.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                t_4.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_4.live()
                        },
                    );
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_1.live(), c"b1b".as_ptr(), &raw const b1b);
            }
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        343,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_9, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_8, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_8.p(), {
                    IsIfTrue(t_9.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_10.p(), b1b);
                        t_10.live()
                    });
                    t_9.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_8.live(), c"ExpectPeeled(b1.if_true, peeled)".as_ptr(), &LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b1.if_true, peeled));
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        344,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_16, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_15, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_14, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                    IsIfFalse(t_15.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_16.p(), b1b);
                        t_16.live()
                    });
                    t_15.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"b1f".as_ptr(), &raw const b1f);
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        345,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        let b2b = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b2.branch, peeled);
        let b2t = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b2.if_true, peeled);
        let b2f = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b2.if_false, peeled);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_22, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_23, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_21, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_20, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_20.p(), {
                    IsBranch(
                        t_21.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_22.p(), p0);
                            t_22.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_23.p(), b1t);
                            t_23.live()
                        },
                    );
                    t_21.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_20.live(), c"b2b".as_ptr(), &raw const b2b);
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        351,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_29, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_28, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_27, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_27.p(), {
                    IsIfTrue(t_28.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_29.p(), b2b);
                        t_29.live()
                    });
                    t_28.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_27.live(), c"b2t".as_ptr(), &raw const b2t);
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        352,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_35, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_34, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_33, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_33.p(), {
                    IsIfFalse(t_34.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_35.p(), b2b);
                        t_35.live()
                    });
                    t_34.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_33.live(), c"b2f".as_ptr(), &raw const b2f);
            }
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        353,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_42, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_43, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_41, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_44, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_45, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_40, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_39, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_39.p(), {
                    IsLoop_Matcher_Node_ptr_ref(
                        t_40.p(),
                        {
                            IsMerge(
                                t_41.p(),
                                {
                                    Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_42.p(), b2t);
                                    t_42.live()
                                },
                                {
                                    Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_43.p(), b2f);
                                    t_43.live()
                                },
                            );
                            t_41.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_44.p(), b2.if_true);
                            t_44.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_45.p(), b2.if_false);
                            t_45.live()
                        },
                    );
                    t_40.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_39.live(), c"loop".as_ptr(), &raw const loop_);
            }
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        355,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_51, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_52, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_50, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_49, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_49.p(), {
                    IsMerge(
                        t_50.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_51.p(), b1.if_false);
                            t_51.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_52.p(), b1f);
                            t_52.live()
                        },
                    );
                    t_50.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_49.live(), c"exit".as_ptr(), &raw const exit);
            }
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        356,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_58, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_59, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_60, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_57, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_56, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_56.p(), {
                    IsReturn(
                        t_57.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_58.p(), p0);
                            t_58.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                t_59.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_59.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_60.p(), exit);
                            t_60.live()
                        },
                    );
                    t_57.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_56.live(), c"r".as_ptr(), &raw const r);
            }
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        357,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
    }
}

pub static LoopPeelingTest_TwoBackedgeLoop_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopPeelingTest_TwoBackedgeLoop_Test_test_info_() {
    *LoopPeelingTest_TwoBackedgeLoop_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9504_59504);
        string::ctor_0(t_1.p(), c"LoopPeelingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TwoBackedgeLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_LoopPeelingTest(),
            SuiteApiResolver::<LoopPeelingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                324,
            ),
            SuiteApiResolver::<LoopPeelingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                324,
            ),
            __Cr_unique_ptr_9504_59504::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LoopPeelingTest_TwoBackedgeLoop_Test>>(TestFactoryImpl::<
                        LoopPeelingTest_TwoBackedgeLoop_Test,
                    >::internal_new_e927e(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopPeelingTest_TwoBackedgeLoop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopPeelingTest::dtor(this as *mut LoopPeelingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTest_TwoBackedgeLoopWithPhi_Test {
    pub base: LoopPeelingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTest_TwoBackedgeLoopWithPhi_Test_vtable {
    pub destroy: unsafe fn(*mut LoopPeelingTest_TwoBackedgeLoopWithPhi_Test),
    pub delete: unsafe fn(*mut LoopPeelingTest_TwoBackedgeLoopWithPhi_Test),
    pub SetUp: unsafe fn(*mut LoopPeelingTest_TwoBackedgeLoopWithPhi_Test),
    pub TearDown: unsafe fn(*mut LoopPeelingTest_TwoBackedgeLoopWithPhi_Test),
    pub TestBody: unsafe fn(*mut LoopPeelingTest_TwoBackedgeLoopWithPhi_Test),
    pub Setup: unsafe fn(*mut LoopPeelingTest_TwoBackedgeLoopWithPhi_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopPeelingTest_TwoBackedgeLoopWithPhi_Test_VTABLE: rt::Const<(
    rt::VTable<LoopPeelingTest_TwoBackedgeLoopWithPhi_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopPeelingTest_TwoBackedgeLoopWithPhi_Test_vtable {
        destroy: LoopPeelingTest_TwoBackedgeLoopWithPhi_Test::dtor,
        delete: |p0| unsafe {
            LoopPeelingTest_TwoBackedgeLoopWithPhi_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopPeelingTest_TwoBackedgeLoopWithPhi_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopPeelingTest_TwoBackedgeLoopWithPhi_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopPeelingTest::ctor(this as *mut LoopPeelingTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopPeelingTest_TwoBackedgeLoopWithPhi_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let loop_ = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Loop(GraphTest::common(this as *mut GraphTest), 3, &FeedbackSource::new()),
            GraphTest::start(this as *mut GraphTest),
            GraphTest::start(this as *mut GraphTest),
            GraphTest::start(this as *mut GraphTest),
        );
        let b1 = LoopPeelingTest::NewBranch(this as *mut LoopPeelingTest, p0, loop_);
        let b2 = LoopPeelingTest::NewBranch(this as *mut LoopPeelingTest, p0, b1.if_true);
        let phi = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Phi(GraphTest::common(this as *mut GraphTest), machine_representation::kTagged, 3),
            GraphTest::Int32Constant(this as *mut GraphTest, 0),
            GraphTest::Int32Constant(this as *mut GraphTest, 1),
            GraphTest::Int32Constant(this as *mut GraphTest, 2),
            loop_,
        );
        Node::ReplaceInput(loop_, 1, b2.if_true);
        Node::ReplaceInput(loop_, 2, b2.if_false);
        let exit = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::LoopExit(GraphTest::common(this as *mut GraphTest)),
            b1.if_false,
            loop_,
        );
        let exit_marker = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::LoopExitValue(
                GraphTest::common(this as *mut GraphTest),
                machine_representation::kTagged,
            ),
            phi,
            exit,
        );
        let r = LoopPeelingTest::InsertReturn(
            this as *mut LoopPeelingTest,
            exit_marker,
            GraphTest::start(this as *mut GraphTest),
            exit,
        );
        let peeled = LoopPeelingTest::PeelOne(this as *mut LoopPeelingTest);
        let b1b = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b1.branch, peeled);
        let b1t = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b1.if_true, peeled);
        let b1f = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b1.if_false, peeled);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_3, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_4, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_1.p(), {
                    IsBranch(
                        t_2.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_3.p(), p0);
                            t_3.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                t_4.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_4.live()
                        },
                    );
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_1.live(), c"b1b".as_ptr(), &raw const b1b);
            }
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        384,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_9, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_8, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_8.p(), {
                    IsIfTrue(t_9.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_10.p(), b1b);
                        t_10.live()
                    });
                    t_9.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_8.live(), c"ExpectPeeled(b1.if_true, peeled)".as_ptr(), &LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b1.if_true, peeled));
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        385,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_16, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_15, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_14, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                    IsIfFalse(t_15.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_16.p(), b1b);
                        t_16.live()
                    });
                    t_15.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"b1f".as_ptr(), &raw const b1f);
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        386,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        let b2b = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b2.branch, peeled);
        let b2t = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b2.if_true, peeled);
        let b2f = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b2.if_false, peeled);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_22, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_23, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_21, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_20, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_20.p(), {
                    IsBranch(
                        t_21.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_22.p(), p0);
                            t_22.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_23.p(), b1t);
                            t_23.live()
                        },
                    );
                    t_21.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_20.live(), c"b2b".as_ptr(), &raw const b2b);
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        392,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_29, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_28, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_27, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_27.p(), {
                    IsIfTrue(t_28.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_29.p(), b2b);
                        t_29.live()
                    });
                    t_28.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_27.live(), c"b2t".as_ptr(), &raw const b2t);
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        393,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_35, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_34, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_33, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_33.p(), {
                    IsIfFalse(t_34.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_35.p(), b2b);
                        t_35.live()
                    });
                    t_34.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_33.live(), c"b2f".as_ptr(), &raw const b2f);
            }
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        394,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_42, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_43, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_41, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_44, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_45, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_40, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_39, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_39.p(), {
                    IsLoop_Matcher_Node_ptr_ref(
                        t_40.p(),
                        {
                            IsMerge(
                                t_41.p(),
                                {
                                    Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_42.p(), b2t);
                                    t_42.live()
                                },
                                {
                                    Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_43.p(), b2f);
                                    t_43.live()
                                },
                            );
                            t_41.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_44.p(), b2.if_true);
                            t_44.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_45.p(), b2.if_false);
                            t_45.live()
                        },
                    );
                    t_40.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_39.live(), c"loop".as_ptr(), &raw const loop_);
            }
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        396,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_51, Matcher<MachineRepresentation, MachineRepresentation>);
                rt::temp!(t_53, Matcher<MachineRepresentation, MachineRepresentation>);
                rt::temp!(t_55, Matcher_i32);
                rt::temp!(t_54, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_57, Matcher_i32);
                rt::temp!(t_56, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_59, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_60, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_58, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_52, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_62, Matcher_i32);
                rt::temp!(t_61, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_64, Matcher_i32);
                rt::temp!(t_63, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_65, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_50, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_49, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_49.p(), {
                    IsPhi_Matcher_Node_ptr_ref(
                        t_50.p(),
                        {
                            Matcher::<MachineRepresentation, MachineRepresentation>::ctor_MachineRepresentation(
                                t_51.p(),
                                machine_representation::kTagged,
                            );
                            t_51.live()
                        },
                        {
                            IsPhi(
                                t_52.p(),
                                {
                                    Matcher::<MachineRepresentation, MachineRepresentation>::ctor_MachineRepresentation(
                                        t_53.p(),
                                        machine_representation::kTagged,
                                    );
                                    t_53.live()
                                },
                                {
                                    IsInt32Constant(t_54.p(), {
                                        Matcher_i32::ctor(t_55.p(), 1);
                                        t_55.live()
                                    });
                                    t_54.live()
                                },
                                {
                                    IsInt32Constant(t_56.p(), {
                                        Matcher_i32::ctor(t_57.p(), 2);
                                        t_57.live()
                                    });
                                    t_56.live()
                                },
                                {
                                    IsMerge(
                                        t_58.p(),
                                        {
                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_59.p(), b2t);
                                            t_59.live()
                                        },
                                        {
                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_60.p(), b2f);
                                            t_60.live()
                                        },
                                    );
                                    t_58.live()
                                },
                            );
                            t_52.live()
                        },
                        {
                            IsInt32Constant(t_61.p(), {
                                Matcher_i32::ctor(t_62.p(), 1);
                                t_62.live()
                            });
                            t_61.live()
                        },
                        {
                            IsInt32Constant(t_63.p(), {
                                Matcher_i32::ctor(t_64.p(), 2);
                                t_64.live()
                            });
                            t_63.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_65.p(), loop_);
                            t_65.live()
                        },
                    );
                    t_50.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_49.live(), c"phi".as_ptr(), &raw const phi);
            }
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_66, Message);
                    rt::temp!(t_68, AssertHelper);
                    Message::ctor(t_66.p());
                    let a_67 = t_66.live() as *const Message;
                    AssertHelper::ctor(
                        t_68.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        402,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_68.live(), a_67);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_71, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_72, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_70, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_69, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_69.p(), {
                    IsMerge(
                        t_70.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_71.p(), b1.if_false);
                            t_71.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_72.p(), b1f);
                            t_72.live()
                        },
                    );
                    t_70.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_69.live(), c"exit".as_ptr(), &raw const exit);
            }
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_73, Message);
                    rt::temp!(t_75, AssertHelper);
                    Message::ctor(t_73.p());
                    let a_74 = t_73.live() as *const Message;
                    AssertHelper::ctor(
                        t_75.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        404,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_75.live(), a_74);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_78, Matcher<MachineRepresentation, MachineRepresentation>);
                rt::temp!(t_79, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_81, Matcher_i32);
                rt::temp!(t_80, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_82, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_77, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_76, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_76.p(), {
                    IsPhi(
                        t_77.p(),
                        {
                            Matcher::<MachineRepresentation, MachineRepresentation>::ctor_MachineRepresentation(
                                t_78.p(),
                                machine_representation::kTagged,
                            );
                            t_78.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_79.p(), phi);
                            t_79.live()
                        },
                        {
                            IsInt32Constant(t_80.p(), {
                                Matcher_i32::ctor(t_81.p(), 0);
                                t_81.live()
                            });
                            t_80.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_82.p(), exit);
                            t_82.live()
                        },
                    );
                    t_77.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_76.live(), c"exit_marker".as_ptr(), &raw const exit_marker);
            }
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_83, Message);
                    rt::temp!(t_85, AssertHelper);
                    Message::ctor(t_83.p());
                    let a_84 = t_83.live() as *const Message;
                    AssertHelper::ctor(
                        t_85.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        406,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_85.live(), a_84);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_88, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_89, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_90, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_87, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_86, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_86.p(), {
                    IsReturn(
                        t_87.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_88.p(), exit_marker);
                            t_88.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                t_89.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_89.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_90.p(), exit);
                            t_90.live()
                        },
                    );
                    t_87.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_86.live(), c"r".as_ptr(), &raw const r);
            }
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_91, Message);
                    rt::temp!(t_93, AssertHelper);
                    Message::ctor(t_91.p());
                    let a_92 = t_91.live() as *const Message;
                    AssertHelper::ctor(
                        t_93.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        407,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_93.live(), a_92);
                }
            }
        }
    }
}

pub static LoopPeelingTest_TwoBackedgeLoopWithPhi_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopPeelingTest_TwoBackedgeLoopWithPhi_Test_test_info_() {
    *LoopPeelingTest_TwoBackedgeLoopWithPhi_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0ec1);
        string::ctor_0(t_1.p(), c"LoopPeelingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TwoBackedgeLoopWithPhi".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_LoopPeelingTest(),
            SuiteApiResolver::<LoopPeelingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                361,
            ),
            SuiteApiResolver::<LoopPeelingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                361,
            ),
            unique_ptr_0ec1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoopPeelingTest_TwoBackedgeLoopWithPhi_Test>>(
                    TestFactoryImpl::<LoopPeelingTest_TwoBackedgeLoopWithPhi_Test>::internal_new_bcb1e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopPeelingTest_TwoBackedgeLoopWithPhi_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopPeelingTest::dtor(this as *mut LoopPeelingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTest_TwoBackedgeLoopWithCounter_Test {
    pub base: LoopPeelingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTest_TwoBackedgeLoopWithCounter_Test_vtable {
    pub destroy: unsafe fn(*mut LoopPeelingTest_TwoBackedgeLoopWithCounter_Test),
    pub delete: unsafe fn(*mut LoopPeelingTest_TwoBackedgeLoopWithCounter_Test),
    pub SetUp: unsafe fn(*mut LoopPeelingTest_TwoBackedgeLoopWithCounter_Test),
    pub TearDown: unsafe fn(*mut LoopPeelingTest_TwoBackedgeLoopWithCounter_Test),
    pub TestBody: unsafe fn(*mut LoopPeelingTest_TwoBackedgeLoopWithCounter_Test),
    pub Setup:
        unsafe fn(*mut LoopPeelingTest_TwoBackedgeLoopWithCounter_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopPeelingTest_TwoBackedgeLoopWithCounter_Test_VTABLE: rt::Const<(
    rt::VTable<LoopPeelingTest_TwoBackedgeLoopWithCounter_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopPeelingTest_TwoBackedgeLoopWithCounter_Test_vtable {
        destroy: LoopPeelingTest_TwoBackedgeLoopWithCounter_Test::dtor,
        delete: |p0| unsafe {
            LoopPeelingTest_TwoBackedgeLoopWithCounter_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopPeelingTest_TwoBackedgeLoopWithCounter_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopPeelingTest_TwoBackedgeLoopWithCounter_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopPeelingTest::ctor(this as *mut LoopPeelingTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopPeelingTest_TwoBackedgeLoopWithCounter_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let loop_ = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Loop(GraphTest::common(this as *mut GraphTest), 3, &FeedbackSource::new()),
            GraphTest::start(this as *mut GraphTest),
            GraphTest::start(this as *mut GraphTest),
            GraphTest::start(this as *mut GraphTest),
        );
        let b1 = LoopPeelingTest::NewBranch(this as *mut LoopPeelingTest, p0, loop_);
        let b2 = LoopPeelingTest::NewBranch(this as *mut LoopPeelingTest, p0, b1.if_true);
        let phi = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Phi(GraphTest::common(this as *mut GraphTest), machine_representation::kTagged, 3),
            GraphTest::Int32Constant(this as *mut GraphTest, 0),
            GraphTest::Int32Constant(this as *mut GraphTest, 1),
            GraphTest::Int32Constant(this as *mut GraphTest, 2),
            loop_,
        );
        Node::ReplaceInput(
            phi,
            1,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                MachineOperatorBuilder::Int32Add(LoopPeelingTest::machine(this as *mut LoopPeelingTest)),
                phi,
                GraphTest::Int32Constant(this as *mut GraphTest, 1),
            ),
        );
        Node::ReplaceInput(
            phi,
            2,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                MachineOperatorBuilder::Int32Add(LoopPeelingTest::machine(this as *mut LoopPeelingTest)),
                phi,
                GraphTest::Int32Constant(this as *mut GraphTest, 2),
            ),
        );
        Node::ReplaceInput(loop_, 1, b2.if_true);
        Node::ReplaceInput(loop_, 2, b2.if_false);
        let exit = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::LoopExit(GraphTest::common(this as *mut GraphTest)),
            b1.if_false,
            loop_,
        );
        let exit_marker = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::LoopExitValue(
                GraphTest::common(this as *mut GraphTest),
                machine_representation::kTagged,
            ),
            phi,
            exit,
        );
        let r = LoopPeelingTest::InsertReturn(
            this as *mut LoopPeelingTest,
            exit_marker,
            GraphTest::start(this as *mut GraphTest),
            exit,
        );
        let peeled = LoopPeelingTest::PeelOne(this as *mut LoopPeelingTest);
        let b1b = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b1.branch, peeled);
        let b1t = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b1.if_true, peeled);
        let b1f = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b1.if_false, peeled);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_3, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_4, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_1.p(), {
                    IsBranch(
                        t_2.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_3.p(), p0);
                            t_3.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                t_4.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_4.live()
                        },
                    );
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_1.live(), c"b1b".as_ptr(), &raw const b1b);
            }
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        439,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_9, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_8, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_8.p(), {
                    IsIfTrue(t_9.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_10.p(), b1b);
                        t_10.live()
                    });
                    t_9.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_8.live(), c"ExpectPeeled(b1.if_true, peeled)".as_ptr(), &LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b1.if_true, peeled));
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        440,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_16, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_15, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_14, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                    IsIfFalse(t_15.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_16.p(), b1b);
                        t_16.live()
                    });
                    t_15.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"b1f".as_ptr(), &raw const b1f);
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        441,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        let b2b = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b2.branch, peeled);
        let b2t = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b2.if_true, peeled);
        let b2f = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b2.if_false, peeled);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_22, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_23, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_21, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_20, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_20.p(), {
                    IsBranch(
                        t_21.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_22.p(), p0);
                            t_22.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_23.p(), b1t);
                            t_23.live()
                        },
                    );
                    t_21.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_20.live(), c"b2b".as_ptr(), &raw const b2b);
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        447,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_29, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_28, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_27, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_27.p(), {
                    IsIfTrue(t_28.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_29.p(), b2b);
                        t_29.live()
                    });
                    t_28.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_27.live(), c"b2t".as_ptr(), &raw const b2t);
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        448,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_35, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_34, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_33, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_33.p(), {
                    IsIfFalse(t_34.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_35.p(), b2b);
                        t_35.live()
                    });
                    t_34.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_33.live(), c"b2f".as_ptr(), &raw const b2f);
            }
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        449,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        let mut entry = Capture_Node_ptr::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_43, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_45, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_46, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_44, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_42, VariadicMatcher_AllOfMatcherImpl_b64e);
                rt::temp!(t_41, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_47, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_48, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_40, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_39, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_39.p(), {
                    IsLoop_Matcher_Node_ptr_ref(
                        t_40.p(),
                        {
                            VariadicMatcher_AllOfMatcherImpl_b64e::to_Matcher_Node_ptr_Node_ptr(t_41.p(), {
                                AllOf_Matcher_Node_ptr_6464(
                                    t_42.p(),
                                    {
                                        CaptureEq_Node_ptr(t_43.p(), &raw mut entry);
                                        t_43.live()
                                    },
                                    {
                                        IsMerge(
                                            t_44.p(),
                                            {
                                                Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_45.p(), b2t);
                                                t_45.live()
                                            },
                                            {
                                                Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_46.p(), b2f);
                                                t_46.live()
                                            },
                                        );
                                        t_44.live()
                                    },
                                );
                                t_42.live()
                            });
                            t_41.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_47.p(), b2.if_true);
                            t_47.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_48.p(), b2.if_false);
                            t_48.live()
                        },
                    );
                    t_40.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_39.live(), c"loop".as_ptr(), &raw const loop_);
            }
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        453,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        let eval = Node::InputAt(phi, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_54, Matcher<MachineRepresentation, MachineRepresentation>);
                rt::temp!(t_57, Matcher_i32);
                rt::temp!(t_56, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_59, Matcher_i32);
                rt::temp!(t_58, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_55, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_62, Matcher_i32);
                rt::temp!(t_61, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_64, Matcher_i32);
                rt::temp!(t_63, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_60, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_65, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_53, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_52, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_52.p(), {
                    IsPhi(
                        t_53.p(),
                        {
                            Matcher::<MachineRepresentation, MachineRepresentation>::ctor_MachineRepresentation(
                                t_54.p(),
                                machine_representation::kTagged,
                            );
                            t_54.live()
                        },
                        {
                            IsInt32Add(
                                t_55.p(),
                                {
                                    IsInt32Constant(t_56.p(), {
                                        Matcher_i32::ctor(t_57.p(), 0);
                                        t_57.live()
                                    });
                                    t_56.live()
                                },
                                {
                                    IsInt32Constant(t_58.p(), {
                                        Matcher_i32::ctor(t_59.p(), 1);
                                        t_59.live()
                                    });
                                    t_58.live()
                                },
                            );
                            t_55.live()
                        },
                        {
                            IsInt32Add(
                                t_60.p(),
                                {
                                    IsInt32Constant(t_61.p(), {
                                        Matcher_i32::ctor(t_62.p(), 0);
                                        t_62.live()
                                    });
                                    t_61.live()
                                },
                                {
                                    IsInt32Constant(t_63.p(), {
                                        Matcher_i32::ctor(t_64.p(), 2);
                                        t_64.live()
                                    });
                                    t_63.live()
                                },
                            );
                            t_60.live()
                        },
                        {
                            CaptureEq_Node_ptr(t_65.p(), &raw mut entry);
                            t_65.live()
                        },
                    );
                    t_53.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_52.live(), c"eval".as_ptr(), &raw const eval);
            }
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_66, Message);
                    rt::temp!(t_68, AssertHelper);
                    Message::ctor(t_66.p());
                    let a_67 = t_66.live() as *const Message;
                    AssertHelper::ctor(
                        t_68.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        460,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_68.live(), a_67);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_71, Matcher<MachineRepresentation, MachineRepresentation>);
                rt::temp!(t_72, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_74, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_76, Matcher_i32);
                rt::temp!(t_75, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_73, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_78, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_80, Matcher_i32);
                rt::temp!(t_79, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_77, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_81, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_70, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_69, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_69.p(), {
                    IsPhi_Matcher_Node_ptr_ref(
                        t_70.p(),
                        {
                            Matcher::<MachineRepresentation, MachineRepresentation>::ctor_MachineRepresentation(
                                t_71.p(),
                                machine_representation::kTagged,
                            );
                            t_71.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_72.p(), eval);
                            t_72.live()
                        },
                        {
                            IsInt32Add(
                                t_73.p(),
                                {
                                    Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_74.p(), phi);
                                    t_74.live()
                                },
                                {
                                    IsInt32Constant(t_75.p(), {
                                        Matcher_i32::ctor(t_76.p(), 1);
                                        t_76.live()
                                    });
                                    t_75.live()
                                },
                            );
                            t_73.live()
                        },
                        {
                            IsInt32Add(
                                t_77.p(),
                                {
                                    Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_78.p(), phi);
                                    t_78.live()
                                },
                                {
                                    IsInt32Constant(t_79.p(), {
                                        Matcher_i32::ctor(t_80.p(), 2);
                                        t_80.live()
                                    });
                                    t_79.live()
                                },
                            );
                            t_77.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_81.p(), loop_);
                            t_81.live()
                        },
                    );
                    t_70.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_69.live(), c"phi".as_ptr(), &raw const phi);
            }
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_82, Message);
                    rt::temp!(t_84, AssertHelper);
                    Message::ctor(t_82.p());
                    let a_83 = t_82.live() as *const Message;
                    AssertHelper::ctor(
                        t_84.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        464,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_84.live(), a_83);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_87, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_88, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_86, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_85, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_85.p(), {
                    IsMerge(
                        t_86.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_87.p(), b1.if_false);
                            t_87.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_88.p(), b1f);
                            t_88.live()
                        },
                    );
                    t_86.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_85.live(), c"exit".as_ptr(), &raw const exit);
            }
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_89, Message);
                    rt::temp!(t_91, AssertHelper);
                    Message::ctor(t_89.p());
                    let a_90 = t_89.live() as *const Message;
                    AssertHelper::ctor(
                        t_91.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        466,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_91.live(), a_90);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_94, Matcher<MachineRepresentation, MachineRepresentation>);
                rt::temp!(t_95, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_97, Matcher_i32);
                rt::temp!(t_96, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_98, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_93, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_92, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_92.p(), {
                    IsPhi(
                        t_93.p(),
                        {
                            Matcher::<MachineRepresentation, MachineRepresentation>::ctor_MachineRepresentation(
                                t_94.p(),
                                machine_representation::kTagged,
                            );
                            t_94.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_95.p(), phi);
                            t_95.live()
                        },
                        {
                            IsInt32Constant(t_96.p(), {
                                Matcher_i32::ctor(t_97.p(), 0);
                                t_97.live()
                            });
                            t_96.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_98.p(), exit);
                            t_98.live()
                        },
                    );
                    t_93.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_92.live(), c"exit_marker".as_ptr(), &raw const exit_marker);
            }
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_99, Message);
                    rt::temp!(t_101, AssertHelper);
                    Message::ctor(t_99.p());
                    let a_100 = t_99.live() as *const Message;
                    AssertHelper::ctor(
                        t_101.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        468,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_101.live(), a_100);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_104, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_105, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_106, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_103, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_102, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_102.p(), {
                    IsReturn(
                        t_103.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_104.p(), exit_marker);
                            t_104.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                t_105.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_105.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_106.p(), exit);
                            t_106.live()
                        },
                    );
                    t_103.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_102.live(), c"r".as_ptr(), &raw const r);
            }
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_107, Message);
                    rt::temp!(t_109, AssertHelper);
                    Message::ctor(t_107.p());
                    let a_108 = t_107.live() as *const Message;
                    AssertHelper::ctor(
                        t_109.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        469,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_109.live(), a_108);
                }
            }
        }
    }
}

pub static LoopPeelingTest_TwoBackedgeLoopWithCounter_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopPeelingTest_TwoBackedgeLoopWithCounter_Test_test_info_() {
    *LoopPeelingTest_TwoBackedgeLoopWithCounter_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8f67_98f67);
        string::ctor_0(t_1.p(), c"LoopPeelingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TwoBackedgeLoopWithCounter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_LoopPeelingTest(),
            SuiteApiResolver::<LoopPeelingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                411,
            ),
            SuiteApiResolver::<LoopPeelingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                411,
            ),
            __Cr_unique_ptr_8f67_98f67::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoopPeelingTest_TwoBackedgeLoopWithCounter_Test>>(
                    TestFactoryImpl::<LoopPeelingTest_TwoBackedgeLoopWithCounter_Test>::internal_new_f3c19(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopPeelingTest_TwoBackedgeLoopWithCounter_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopPeelingTest::dtor(this as *mut LoopPeelingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTest_TwoExitLoop_Test {
    pub base: LoopPeelingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTest_TwoExitLoop_Test_vtable {
    pub destroy: unsafe fn(*mut LoopPeelingTest_TwoExitLoop_Test),
    pub delete: unsafe fn(*mut LoopPeelingTest_TwoExitLoop_Test),
    pub SetUp: unsafe fn(*mut LoopPeelingTest_TwoExitLoop_Test),
    pub TearDown: unsafe fn(*mut LoopPeelingTest_TwoExitLoop_Test),
    pub TestBody: unsafe fn(*mut LoopPeelingTest_TwoExitLoop_Test),
    pub Setup: unsafe fn(*mut LoopPeelingTest_TwoExitLoop_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopPeelingTest_TwoExitLoop_Test_VTABLE: rt::Const<(rt::VTable<LoopPeelingTest_TwoExitLoop_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoopPeelingTest_TwoExitLoop_Test_vtable {
            destroy: LoopPeelingTest_TwoExitLoop_Test::dtor,
            delete: |p0| unsafe {
                LoopPeelingTest_TwoExitLoop_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LoopPeelingTest_TwoExitLoop_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LoopPeelingTest_TwoExitLoop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopPeelingTest::ctor(this as *mut LoopPeelingTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopPeelingTest_TwoExitLoop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let loop_ = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Loop(GraphTest::common(this as *mut GraphTest), 2, &FeedbackSource::new()),
            GraphTest::start(this as *mut GraphTest),
            GraphTest::start(this as *mut GraphTest),
        );
        let b1 = LoopPeelingTest::NewBranch(this as *mut LoopPeelingTest, p0, loop_);
        let b2 = LoopPeelingTest::NewBranch(this as *mut LoopPeelingTest, p0, b1.if_true);
        Node::ReplaceInput(loop_, 1, b2.if_true);
        let exit1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::LoopExit(GraphTest::common(this as *mut GraphTest)),
            b1.if_false,
            loop_,
        );
        let exit2 = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::LoopExit(GraphTest::common(this as *mut GraphTest)),
            b2.if_false,
            loop_,
        );
        let merge = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
            exit1,
            exit2,
        );
        let r = LoopPeelingTest::InsertReturn(
            this as *mut LoopPeelingTest,
            p0,
            GraphTest::start(this as *mut GraphTest),
            merge,
        );
        let peeled = LoopPeelingTest::PeelOne(this as *mut LoopPeelingTest);
        let b1p = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b1.branch, peeled);
        let if_true1p = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b1.if_true, peeled);
        let if_false1p = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b1.if_false, peeled);
        let b2p = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b2.branch, peeled);
        let if_true2p = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b2.if_true, peeled);
        let if_false2p = LoopPeelingTest::ExpectPeeled(this as *mut LoopPeelingTest, b2.if_false, peeled);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_3, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_4, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_1.p(), {
                    IsBranch(
                        t_2.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_3.p(), p0);
                            t_3.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                t_4.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_4.live()
                        },
                    );
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_1.live(), c"b1p".as_ptr(), &raw const b1p);
            }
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        496,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_9, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_8, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_8.p(), {
                    IsIfTrue(t_9.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_10.p(), b1p);
                        t_10.live()
                    });
                    t_9.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_8.live(), c"if_true1p".as_ptr(), &raw const if_true1p);
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        497,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_16, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_15, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_14, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                    IsIfFalse(t_15.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_16.p(), b1p);
                        t_16.live()
                    });
                    t_15.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"if_false1p".as_ptr(), &raw const if_false1p);
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        498,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_22, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_23, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_21, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_20, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_20.p(), {
                    IsBranch(
                        t_21.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_22.p(), p0);
                            t_22.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_23.p(), if_true1p);
                            t_23.live()
                        },
                    );
                    t_21.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_20.live(), c"b2p".as_ptr(), &raw const b2p);
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        500,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_29, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_28, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_27, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_27.p(), {
                    IsIfTrue(t_28.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_29.p(), b2p);
                        t_29.live()
                    });
                    t_28.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_27.live(), c"if_true2p".as_ptr(), &raw const if_true2p);
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        501,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_35, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_34, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_33, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_33.p(), {
                    IsIfFalse(t_34.p(), {
                        Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_35.p(), b2p);
                        t_35.live()
                    });
                    t_34.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_33.live(), c"if_false2p".as_ptr(), &raw const if_false2p);
            }
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        502,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_41, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_42, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_40, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_39, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_39.p(), {
                    IsMerge(
                        t_40.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_41.p(), b1.if_false);
                            t_41.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_42.p(), if_false1p);
                            t_42.live()
                        },
                    );
                    t_40.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_39.live(), c"exit1".as_ptr(), &raw const exit1);
            }
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        504,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_48, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_49, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_47, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_46, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_46.p(), {
                    IsMerge(
                        t_47.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_48.p(), b2.if_false);
                            t_48.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_49.p(), if_false2p);
                            t_49.live()
                        },
                    );
                    t_47.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_46.live(), c"exit2".as_ptr(), &raw const exit2);
            }
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_50, Message);
                    rt::temp!(t_52, AssertHelper);
                    Message::ctor(t_50.p());
                    let a_51 = t_50.live() as *const Message;
                    AssertHelper::ctor(
                        t_52.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        505,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_52.live(), a_51);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_55, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_56, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_54, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_53, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_53.p(), {
                    IsLoop(
                        t_54.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_55.p(), if_true2p);
                            t_55.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_56.p(), b2.if_true);
                            t_56.live()
                        },
                    );
                    t_54.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_53.live(), c"loop".as_ptr(), &raw const loop_);
            }
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        507,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_62, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_63, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_61, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_60, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_60.p(), {
                    IsMerge(
                        t_61.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_62.p(), exit1);
                            t_62.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_63.p(), exit2);
                            t_63.live()
                        },
                    );
                    t_61.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_60.live(), c"merge".as_ptr(), &raw const merge);
            }
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        509,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_69, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_70, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_71, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_68, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_67, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_67.p(), {
                    IsReturn(
                        t_68.p(),
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_69.p(), p0);
                            t_69.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                t_70.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_70.live()
                        },
                        {
                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_71.p(), merge);
                            t_71.live()
                        },
                    );
                    t_68.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_67.live(), c"r".as_ptr(), &raw const r);
            }
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_72, Message);
                    rt::temp!(t_74, AssertHelper);
                    Message::ctor(t_72.p());
                    let a_73 = t_72.live() as *const Message;
                    AssertHelper::ctor(
                        t_74.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        510,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_74.live(), a_73);
                }
            }
        }
    }
}

pub static LoopPeelingTest_TwoExitLoop_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopPeelingTest_TwoExitLoop_Test_test_info_() {
    *LoopPeelingTest_TwoExitLoop_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_561f);
        string::ctor_0(t_1.p(), c"LoopPeelingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TwoExitLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_LoopPeelingTest(),
            SuiteApiResolver::<LoopPeelingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                472,
            ),
            SuiteApiResolver::<LoopPeelingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                472,
            ),
            unique_ptr_561f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoopPeelingTest_TwoExitLoop_Test>>(TestFactoryImpl::<
                    LoopPeelingTest_TwoExitLoop_Test,
                >::internal_new_6ab34(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopPeelingTest_TwoExitLoop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopPeelingTest::dtor(this as *mut LoopPeelingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTest_SimpleLoopWithUnmarkedExit_Test {
    pub base: LoopPeelingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTest_SimpleLoopWithUnmarkedExit_Test_vtable {
    pub destroy: unsafe fn(*mut LoopPeelingTest_SimpleLoopWithUnmarkedExit_Test),
    pub delete: unsafe fn(*mut LoopPeelingTest_SimpleLoopWithUnmarkedExit_Test),
    pub SetUp: unsafe fn(*mut LoopPeelingTest_SimpleLoopWithUnmarkedExit_Test),
    pub TearDown: unsafe fn(*mut LoopPeelingTest_SimpleLoopWithUnmarkedExit_Test),
    pub TestBody: unsafe fn(*mut LoopPeelingTest_SimpleLoopWithUnmarkedExit_Test),
    pub Setup:
        unsafe fn(*mut LoopPeelingTest_SimpleLoopWithUnmarkedExit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopPeelingTest_SimpleLoopWithUnmarkedExit_Test_VTABLE: rt::Const<(
    rt::VTable<LoopPeelingTest_SimpleLoopWithUnmarkedExit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopPeelingTest_SimpleLoopWithUnmarkedExit_Test_vtable {
        destroy: LoopPeelingTest_SimpleLoopWithUnmarkedExit_Test::dtor,
        delete: |p0| unsafe {
            LoopPeelingTest_SimpleLoopWithUnmarkedExit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoopPeelingTest_SimpleLoopWithUnmarkedExit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoopPeelingTest_SimpleLoopWithUnmarkedExit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopPeelingTest::ctor(this as *mut LoopPeelingTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopPeelingTest_SimpleLoopWithUnmarkedExit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let loop_ = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Loop(GraphTest::common(this as *mut GraphTest), 2, &FeedbackSource::new()),
            GraphTest::start(this as *mut GraphTest),
            GraphTest::start(this as *mut GraphTest),
        );
        let b = LoopPeelingTest::NewBranch(this as *mut LoopPeelingTest, p0, loop_);
        Node::ReplaceInput(loop_, 1, b.if_true);
        LoopPeelingTest::InsertReturn(
            this as *mut LoopPeelingTest,
            p0,
            GraphTest::start(this as *mut GraphTest),
            b.if_false,
        );
        let loop_tree = LoopPeelingTest::GetLoopTree(this as *mut LoopPeelingTest);
        let outer_loop = *ZoneVector::<*mut LoopTree_Loop>::op_index_const(LoopTree::outer_loops(loop_tree), 0);
        let mut peeler = LoopPeeler::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            loop_tree,
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            GraphTest::source_positions(this as *mut GraphTest),
            GraphTest::node_origins(this as *mut GraphTest),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(LoopPeeler::CanPeel(&raw mut peeler, outer_loop)),
                expected_result: false,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        526,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"peeler.CanPeel(outer_loop)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static LoopPeelingTest_SimpleLoopWithUnmarkedExit_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoopPeelingTest_SimpleLoopWithUnmarkedExit_Test_test_info_() {
    *LoopPeelingTest_SimpleLoopWithUnmarkedExit_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5b1b_35b1b);
        string::ctor_0(t_1.p(), c"LoopPeelingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleLoopWithUnmarkedExit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_LoopPeelingTest(),
            SuiteApiResolver::<LoopPeelingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                513,
            ),
            SuiteApiResolver::<LoopPeelingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                513,
            ),
            __Cr_unique_ptr_5b1b_35b1b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoopPeelingTest_SimpleLoopWithUnmarkedExit_Test>>(
                    TestFactoryImpl::<LoopPeelingTest_SimpleLoopWithUnmarkedExit_Test>::internal_new_4cba5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopPeelingTest_SimpleLoopWithUnmarkedExit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopPeelingTest::dtor(this as *mut LoopPeelingTest); }
}
