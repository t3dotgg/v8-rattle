// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/node-matchers-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_2cad_e2cad, __Cr_unique_ptr_7b31_c7b31, __Cr_unique_ptr_ac74_8ac74, make_unique_T_712,
    unique_ptr_b587, unique_ptr_ece1, unique_ptr_fe76,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::codegen::machine_type::{MachineType, machine_representation};
use crate::src::common::globals::branch_hint;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, branch_semantics};
use crate::src::compiler::machine_operator::{
    MachineOperatorBuilder, MachineOperatorBuilder_AlignmentRequirements, StoreRepresentation,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{
    AddMatcher, BaseWithIndexAndDisplacementMatcher, BinopMatcher, BranchMatcher, DiamondMatcher, DisplacementMode,
    Int32AddMatcher, Int64AddMatcher, IntMatcher, kNegativeDisplacement, kPositiveDisplacement,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::write_barrier_kind::kNoWriteBarrier;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_NodeMatcherTest;
use crate::test_::unittests::test_utils::TestWithNativeContextAndZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTest {
    pub base: GraphTest,
    pub machine_: MachineOperatorBuilder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTest_vtable {
    pub destroy: unsafe fn(*mut NodeMatcherTest),
    pub delete: unsafe fn(*mut NodeMatcherTest),
    pub SetUp: unsafe fn(*mut NodeMatcherTest),
    pub TearDown: unsafe fn(*mut NodeMatcherTest),
    pub TestBody: unsafe fn(*mut NodeMatcherTest),
    pub Setup: unsafe fn(*mut NodeMatcherTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeMatcherTest_VTABLE: rt::Const<(rt::VTable<NodeMatcherTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeMatcherTest_vtable {
        destroy: NodeMatcherTest::dtor,
        delete: |p0| unsafe {
            NodeMatcherTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodeMatcherTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphTest::ctor(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) = &raw const NodeMatcherTest_VTABLE.0.0.slots as *const rt::Table;
        MachineOperatorBuilder::ctor(
            &raw mut (*this).machine_,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphTest::dtor(this as *mut GraphTest); }

    #[inline]
    pub unsafe fn machine(this: *mut Self) -> *mut MachineOperatorBuilder { &raw mut (*this).machine_ }
}

pub unsafe fn CheckBaseWithIndexAndDisplacement<
    T: Copy,
    const N: u32,
    const M: u8,
    const K: u32,
    const L: u32,
    const N2: u32,
    const N2_2: u32,
>(
    matcher: *mut BaseWithIndexAndDisplacementMatcher<AddMatcher<BinopMatcher<IntMatcher<T, N>, M>, K, L, N2, N2_2>>,
    index: *mut Node,
    scale: i32,
    base: *mut Node,
    displacement: *mut Node,
    displacement_mode: DisplacementMode,
) {
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(BaseWithIndexAndDisplacementMatcher::<
                AddMatcher<BinopMatcher<IntMatcher<T, N>, M>, K, L, N2, N2_2>,
            >::matches(matcher)),
            expected_result: true,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                        __size_: 55,
                        _of: std::marker::PhantomData,
                    },
                    35,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"matcher->matches()".as_ptr(),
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
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(&raw mut gtest_ar, c"index".as_ptr(), c"matcher->index()".as_ptr(), &raw const index, &BaseWithIndexAndDisplacementMatcher::<AddMatcher<BinopMatcher<IntMatcher<T, N>, M>, K, L, N2, N2_2>>::index(matcher));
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
                    c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                    36,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_7.live(), a_6);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"scale".as_ptr(), c"matcher->scale()".as_ptr(), &raw const scale, &BaseWithIndexAndDisplacementMatcher::<AddMatcher<BinopMatcher<IntMatcher<T, N>, M>, K, L, N2, N2_2>>::scale(matcher));
        let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_8, Message);
                rt::temp!(t_10, AssertHelper);
                Message::ctor(t_8.p());
                let a_9 = t_8.live() as *const Message;
                AssertHelper::ctor(
                    t_10.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                    37,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_10.live(), a_9);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
            &raw mut gtest_ar,
            c"base".as_ptr(),
            c"matcher->base()".as_ptr(),
            &raw const base,
            &BaseWithIndexAndDisplacementMatcher::<AddMatcher<BinopMatcher<IntMatcher<T, N>, M>, K, L, N2, N2_2>>::base(
                matcher,
            ),
        );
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
                    c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                    38,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_13.live(), a_12);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(&raw mut gtest_ar, c"displacement".as_ptr(), c"matcher->displacement()".as_ptr(), &raw const displacement, &BaseWithIndexAndDisplacementMatcher::<AddMatcher<BinopMatcher<IntMatcher<T, N>, M>, K, L, N2, N2_2>>::displacement(matcher));
        let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_14, Message);
                rt::temp!(t_16, AssertHelper);
                Message::ctor(t_14.p());
                let a_15 = t_14.live() as *const Message;
                AssertHelper::ctor(
                    t_16.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                    39,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_16.live(), a_15);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(&raw mut gtest_ar, c"displacement_mode".as_ptr(), c"matcher->displacement_mode()".as_ptr(), &raw const displacement_mode, &BaseWithIndexAndDisplacementMatcher::<AddMatcher<BinopMatcher<IntMatcher<T, N>, M>, K, L, N2, N2_2>>::displacement_mode(matcher));
        let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_17, Message);
                rt::temp!(t_19, AssertHelper);
                Message::ctor(t_17.p());
                let a_18 = t_17.live() as *const Message;
                AssertHelper::ctor(
                    t_19.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                    40,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_19.live(), a_18);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTest_ScaledWithOffset32Matcher_Test {
    pub base: NodeMatcherTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTest_ScaledWithOffset32Matcher_Test_vtable {
    pub destroy: unsafe fn(*mut NodeMatcherTest_ScaledWithOffset32Matcher_Test),
    pub delete: unsafe fn(*mut NodeMatcherTest_ScaledWithOffset32Matcher_Test),
    pub SetUp: unsafe fn(*mut NodeMatcherTest_ScaledWithOffset32Matcher_Test),
    pub TearDown: unsafe fn(*mut NodeMatcherTest_ScaledWithOffset32Matcher_Test),
    pub TestBody: unsafe fn(*mut NodeMatcherTest_ScaledWithOffset32Matcher_Test),
    pub Setup:
        unsafe fn(*mut NodeMatcherTest_ScaledWithOffset32Matcher_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeMatcherTest_ScaledWithOffset32Matcher_Test_VTABLE: rt::Const<(
    rt::VTable<NodeMatcherTest_ScaledWithOffset32Matcher_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeMatcherTest_ScaledWithOffset32Matcher_Test_vtable {
        destroy: NodeMatcherTest_ScaledWithOffset32Matcher_Test::dtor,
        delete: |p0| unsafe {
            NodeMatcherTest_ScaledWithOffset32Matcher_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NodeMatcherTest_ScaledWithOffset32Matcher_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodeMatcherTest_ScaledWithOffset32Matcher_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeMatcherTest::ctor(this as *mut NodeMatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const NodeMatcherTest_ScaledWithOffset32Matcher_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TFGraph::SetStart(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::NewNode(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Start(GraphTest::common(this as *mut GraphTest), 0),
            ),
        );
        let d0_op = CommonOperatorBuilder::Int32Constant(GraphTest::common(this as *mut GraphTest), 0);
        let d0 = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), d0_op);
        let d1_op = CommonOperatorBuilder::Int32Constant(GraphTest::common(this as *mut GraphTest), 1);
        let d1 = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), d1_op);
        let d2_op = CommonOperatorBuilder::Int32Constant(GraphTest::common(this as *mut GraphTest), 2);
        let d2 = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), d2_op);
        let d3_op = CommonOperatorBuilder::Int32Constant(GraphTest::common(this as *mut GraphTest), 3);
        let d3 = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), d3_op);
        let d4_op = CommonOperatorBuilder::Int32Constant(GraphTest::common(this as *mut GraphTest), 4);
        let d4 = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), d4_op);
        let d5_op = CommonOperatorBuilder::Int32Constant(GraphTest::common(this as *mut GraphTest), 5);
        let d5 = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), d5_op);
        let d7_op = CommonOperatorBuilder::Int32Constant(GraphTest::common(this as *mut GraphTest), 7);
        let d7 = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), d7_op);
        let d8_op = CommonOperatorBuilder::Int32Constant(GraphTest::common(this as *mut GraphTest), 8);
        let d8 = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), d8_op);
        let d9_op = CommonOperatorBuilder::Int32Constant(GraphTest::common(this as *mut GraphTest), 9);
        let d9 = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), d9_op);
        let d15_op = CommonOperatorBuilder::Int32Constant(GraphTest::common(this as *mut GraphTest), 15);
        let d15 = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), d15_op);
        let b0_op =
            CommonOperatorBuilder::Parameter(GraphTest::common(this as *mut GraphTest), 0, std::ptr::null::<i8>());
        let b0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            b0_op,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let b1_op =
            CommonOperatorBuilder::Parameter(GraphTest::common(this as *mut GraphTest), 1, std::ptr::null::<i8>());
        let b1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            b1_op,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let p1_op =
            CommonOperatorBuilder::Parameter(GraphTest::common(this as *mut GraphTest), 3, std::ptr::null::<i8>());
        let p1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            p1_op,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let a_op = MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest));
        let sub_op = MachineOperatorBuilder::Int32Sub(NodeMatcherTest::machine(this as *mut NodeMatcherTest));
        let m_op = MachineOperatorBuilder::Int32Mul(NodeMatcherTest::machine(this as *mut NodeMatcherTest));
        let mut m1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        let mut m2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        let m3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d3);
        let mut m4 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d5);
        TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d7);
        let mut m8 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d9);
        let s_op = MachineOperatorBuilder::Word32Shl(NodeMatcherTest::machine(this as *mut NodeMatcherTest));
        let mut s0 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        let mut s1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        let mut s2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        let mut s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let s4 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d4);
        let rep = StoreRepresentation::new(machine_representation::kWord32, kNoWriteBarrier);
        // 1 INPUT

        // Only relevant test dases is Checking for non-match.
        let match0 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(d15);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::matches(&raw const match0),
                ),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        146,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"match0.matches()".as_ptr(),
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
        // 2 INPUT

        // (B0 + B1) -> [B0, 0, B1, NULL]
        let mut match1 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, b1),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match1,
            b1,
            0,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (B0 + D15) -> [NULL, 0, B0, D15]
        let mut match2 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match2,
            std::ptr::null_mut::<Node>(),
            0,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // (D15 + B0) -> [NULL, 0, B0, D15]
        let mut match3 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match3,
            std::ptr::null_mut::<Node>(),
            0,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // (B0 + M1) -> [p1, 0, B0, NULL]
        let mut match4 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, m1),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match4,
            p1,
            0,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (M1 + B0) -> [p1, 0, B0, NULL]
        m1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        let mut match5 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m1, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match5,
            p1,
            0,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + M1) -> [P1, 0, NULL, D15]
        m1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        let mut match6 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, m1),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match6,
            p1,
            0,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (M1 + D15) -> [P1, 0, NULL, D15]
        m1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        let mut match7 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m1, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match7,
            p1,
            0,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + S0) -> [p1, 0, B0, NULL]
        let mut match8 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, s0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match8,
            p1,
            0,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S0 + B0) -> [p1, 0, B0, NULL]
        s0 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        let mut match9 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s0, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match9,
            p1,
            0,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + S0) -> [P1, 0, NULL, D15]
        s0 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        let mut match10 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match10,
            p1,
            0,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (S0 + D15) -> [P1, 0, NULL, D15]
        s0 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        let mut match11 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s0, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match11,
            p1,
            0,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + M2) -> [p1, 1, B0, NULL]
        let mut match12 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, m2),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match12,
            p1,
            1,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (M2 + B0) -> [p1, 1, B0, NULL]
        m2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        let mut match13 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m2, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match13,
            p1,
            1,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + M2) -> [P1, 1, NULL, D15]
        m2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        let mut match14 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, m2),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match14,
            p1,
            1,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (M2 + D15) -> [P1, 1, NULL, D15]
        m2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        let mut match15 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m2, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match15,
            p1,
            1,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + S1) -> [p1, 1, B0, NULL]
        let mut match16 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, s1),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match16,
            p1,
            1,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S1 + B0) -> [p1, 1, B0, NULL]
        s1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        let mut match17 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s1, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match17,
            p1,
            1,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + S1) -> [P1, 1, NULL, D15]
        s1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        let mut match18 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s1),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match18,
            p1,
            1,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (S1 + D15) -> [P1, 1, NULL, D15]
        s1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        let mut match19 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s1, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match19,
            p1,
            1,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + M4) -> [p1, 2, B0, NULL]
        let mut match20 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, m4),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match20,
            p1,
            2,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (M4 + B0) -> [p1, 2, B0, NULL]
        m4 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        let mut match21 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m4, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match21,
            p1,
            2,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + M4) -> [p1, 2, NULL, D15]
        m4 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        let mut match22 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, m4),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match22,
            p1,
            2,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (M4 + D15) -> [p1, 2, NULL, D15]
        m4 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        let mut match23 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m4, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match23,
            p1,
            2,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + S2) -> [p1, 2, B0, NULL]
        let mut match24 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, s2),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match24,
            p1,
            2,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S2 + B0) -> [p1, 2, B0, NULL]
        s2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        let mut match25 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s2, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match25,
            p1,
            2,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + S2) -> [p1, 2, NULL, D15]
        s2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        let mut match26 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s2),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match26,
            p1,
            2,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (S2 + D15) -> [p1, 2, NULL, D15]
        s2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        let mut match27 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s2, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match27,
            p1,
            2,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + M8) -> [p1, 2, B0, NULL]
        let mut match28 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, m8),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match28,
            p1,
            3,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (M8 + B0) -> [p1, 2, B0, NULL]
        m8 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        let mut match29 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m8, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match29,
            p1,
            3,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + M8) -> [p1, 2, NULL, D15]
        m8 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        let mut match30 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, m8),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match30,
            p1,
            3,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (M8 + D15) -> [p1, 2, NULL, D15]
        m8 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        let mut match31 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m8, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match31,
            p1,
            3,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + S3) -> [p1, 2, B0, NULL]
        let mut match32 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, s3),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match32,
            p1,
            3,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S3 + B0) -> [p1, 2, B0, NULL]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match33 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match33,
            p1,
            3,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + S3) -> [p1, 2, NULL, D15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match34 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match34,
            p1,
            3,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (S3 + D15) -> [p1, 2, NULL, D15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match35 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match35,
            p1,
            3,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // 2 INPUT - NEGATIVE CASES

        // (M3 + B1) -> [B0, 0, M3, NULL]
        let mut match36 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b1, m3),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match36,
            m3,
            0,
            b1,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S4 + B1) -> [B0, 0, S4, NULL]
        let mut match37 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b1, s4),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match37,
            s4,
            0,
            b1,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // 3 INPUT

        // (D15 + S3) + B0 -> [p1, 2, b0, d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match38 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                a_op,
                TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3),
                b0,
            ),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match38,
            p1,
            3,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // (B0 + D15) + S3 -> [p1, 2, b0, d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match39 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                a_op,
                TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15),
                s3,
            ),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match39,
            p1,
            3,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // (S3 + B0) + D15 -> [p1, 2, b0, d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match40 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                a_op,
                TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0),
                d15,
            ),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match40,
            p1,
            3,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // D15 + (S3 + B0) -> [p1, 2, b0, d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match41 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                a_op,
                d15,
                TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0),
            ),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match41,
            p1,
            3,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // B0 + (D15 + S3) -> [p1, 2, b0, d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match42 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                a_op,
                b0,
                TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3),
            ),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match42,
            p1,
            3,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // S3 + (B0 + D15) -> [p1, 2, b0, d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match43 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                a_op,
                s3,
                TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15),
            ),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match43,
            p1,
            3,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // S3 + (B0 - D15) -> [p1, 2, b0, d15, true]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match44 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                a_op,
                s3,
                TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), sub_op, b0, d15),
            ),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match44,
            p1,
            3,
            b0,
            d15,
            kNegativeDisplacement,
        );
        // B0 + (B1 - D15) -> [p1, 2, b0, d15, true]
        let mut match45 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                a_op,
                b0,
                TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), sub_op, b1, d15),
            ),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match45,
            b1,
            0,
            b0,
            d15,
            kNegativeDisplacement,
        );
        // (B0 - D15) + S3 -> [p1, 2, b0, d15, true]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match46 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                a_op,
                TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), sub_op, b0, d15),
                s3,
            ),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match46,
            p1,
            3,
            b0,
            d15,
            kNegativeDisplacement,
        );
        // 4 INPUT - with addressing operand uses

        // (B0 + M1) -> [p1, 0, B0, NULL]
        m1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        let mut match47 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, m1),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match47,
            p1,
            0,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (M1 + B0) -> [p1, 0, B0, NULL]
        m1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        let mut match48 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m1, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match48,
            p1,
            0,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + M1) -> [P1, 0, NULL, D15]
        m1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        let mut match49 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, m1),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match49,
            p1,
            0,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (M1 + D15) -> [P1, 0, NULL, D15]
        m1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        let mut match50 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m1, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match50,
            p1,
            0,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + S0) -> [p1, 0, B0, NULL]
        s0 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s0,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        let mut match51 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, s0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match51,
            p1,
            0,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S0 + B0) -> [p1, 0, B0, NULL]
        s0 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s0,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        let mut match52 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s0, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match52,
            p1,
            0,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + S0) -> [P1, 0, NULL, D15]
        s0 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s0,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        let mut match53 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match53,
            p1,
            0,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (S0 + D15) -> [P1, 0, NULL, D15]
        s0 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s0,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        let mut match54 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s0, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match54,
            p1,
            0,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + M2) -> [p1, 1, B0, NULL]
        m2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        let mut match55 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, m2),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match55,
            p1,
            1,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (M2 + B0) -> [p1, 1, B0, NULL]
        m2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        let mut match56 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m2, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match56,
            p1,
            1,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + M2) -> [P1, 1, NULL, D15]
        m2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        let mut match57 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, m2),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match57,
            p1,
            1,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (M2 + D15) -> [P1, 1, NULL, D15]
        m2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        let mut match58 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m2, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match58,
            p1,
            1,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + S1) -> [p1, 1, B0, NULL]
        s1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        let mut match59 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, s1),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match59,
            p1,
            1,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S1 + B0) -> [p1, 1, B0, NULL]
        s1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        let mut match60 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s1, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match60,
            p1,
            1,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + S1) -> [P1, 1, NULL, D15]
        s1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        let mut match61 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s1),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match61,
            p1,
            1,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (S1 + D15) -> [P1, 1, NULL, D15]
        s1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        let mut match62 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s1, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match62,
            p1,
            1,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + M4) -> [p1, 2, B0, NULL]
        m4 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m4,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m4,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        let mut match63 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, m4),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match63,
            p1,
            2,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (M4 + B0) -> [p1, 2, B0, NULL]
        m4 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m4,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m4,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        let mut match64 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m4, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match64,
            p1,
            2,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + M4) -> [p1, 2, NULL, D15]
        m4 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m4,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m4,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        let mut match65 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, m4),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match65,
            p1,
            2,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (M4 + D15) -> [p1, 2, NULL, D15]
        m4 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m4,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m4,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        let mut match66 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m4, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match66,
            p1,
            2,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + S2) -> [p1, 2, B0, NULL]
        s2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        let mut match67 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, s2),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match67,
            p1,
            2,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S2 + B0) -> [p1, 2, B0, NULL]
        s2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        let mut match68 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s2, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match68,
            p1,
            2,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + S2) -> [p1, 2, NULL, D15]
        s2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        let mut match69 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s2),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match69,
            p1,
            2,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (S2 + D15) -> [p1, 2, NULL, D15]
        s2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        let mut match70 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s2, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match70,
            p1,
            2,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + M8) -> [p1, 2, B0, NULL]
        m8 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m8,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m8,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        let mut match71 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, m8),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match71,
            p1,
            3,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (M8 + B0) -> [p1, 2, B0, NULL]
        m8 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m8,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m8,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        let mut match72 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m8, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match72,
            p1,
            3,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + M8) -> [p1, 2, NULL, D15]
        m8 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m8,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m8,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        let mut match73 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, m8),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match73,
            p1,
            3,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (M8 + D15) -> [p1, 2, NULL, D15]
        m8 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m8,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m8,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        let mut match74 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m8, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match74,
            p1,
            3,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + S3) -> [p1, 2, B0, NULL]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s3,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s3,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        let mut match75 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, s3),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match75,
            p1,
            3,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S3 + B0) -> [p1, 2, B0, NULL]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s3,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s3,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        let mut match76 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match76,
            p1,
            3,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + S3) -> [p1, 2, NULL, D15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s3,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s3,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        let mut match77 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match77,
            p1,
            3,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (S3 + D15) -> [p1, 2, NULL, D15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s3,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s3,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        let mut match78 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match78,
            p1,
            3,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (D15 + S3) + B0 -> [p1, 2, b0, d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match79 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, temp, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match79,
            p1,
            3,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // (B0 + D15) + S3 -> [p1, 2, b0, d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match80 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, temp, s3),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match80,
            p1,
            3,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // (S3 + B0) + D15 -> [NULL, 0, (s3 + b0), d15]
        // Avoid changing simple addressing to complex addressing
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match81 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, temp, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match81,
            std::ptr::null_mut::<Node>(),
            0,
            temp,
            d15,
            kPositiveDisplacement,
        );
        // D15 + (S3 + B0) -> [NULL, 0, (s3 + b0), d15]
        // Avoid changing simple addressing to complex addressing
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match82 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, temp),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match82,
            std::ptr::null_mut::<Node>(),
            0,
            temp,
            d15,
            kPositiveDisplacement,
        );
        // B0 + (D15 + S3) -> [p1, 2, b0, d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match83 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, temp),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match83,
            p1,
            3,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // S3 + (B0 + D15) -> [p1, 2, b0, d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match84 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, temp),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match84,
            p1,
            3,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // S3 + (B0 - D15) -> [p1, 2, b0, d15, true]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), sub_op, b0, d15);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match85 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, temp),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match85,
            p1,
            3,
            b0,
            d15,
            kNegativeDisplacement,
        );
        // B0 + (B1 - D15) -> [p1, 2, b0, d15, true]
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), sub_op, b1, d15);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match86 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, temp),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match86,
            b1,
            0,
            b0,
            d15,
            kNegativeDisplacement,
        );
        // (B0 - D15) + S3 -> [p1, 2, b0, d15, true]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), sub_op, b0, d15);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match87 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, temp, s3),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match87,
            p1,
            3,
            b0,
            d15,
            kNegativeDisplacement,
        );
        // (B0 + B1) + D15 -> [NULL, 0, (b0 + b1), d15]
        // Avoid changing simple addressing to complex addressing
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, b1);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match88 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, temp, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match88,
            std::ptr::null_mut::<Node>(),
            0,
            temp,
            d15,
            kPositiveDisplacement,
        );
        // D15 + (B0 + B1) -> [NULL, 0, (b0 + b1), d15]
        // Avoid changing simple addressing to complex addressing
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, b1);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match89 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, temp),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match89,
            std::ptr::null_mut::<Node>(),
            0,
            temp,
            d15,
            kPositiveDisplacement,
        );
        // 5 INPUT - with none-addressing operand uses

        // (B0 + M1) -> [b0, 0, m1, NULL]
        m1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match90 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, m1),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match90,
            b0,
            0,
            m1,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (M1 + B0) -> [b0, 0, m1, NULL]
        m1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match91 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m1, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match91,
            b0,
            0,
            m1,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + M1) -> [NULL, 0, m1, d15]
        m1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match92 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, m1),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match92,
            std::ptr::null_mut::<Node>(),
            0,
            m1,
            d15,
            kPositiveDisplacement,
        );
        // (M1 + D15) -> [NULL, 0, m1, d15]
        m1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match93 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m1, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match93,
            std::ptr::null_mut::<Node>(),
            0,
            m1,
            d15,
            kPositiveDisplacement,
        );
        // (B0 + S0) -> [b0, 0, s0, NULL]
        s0 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match94 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, s0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match94,
            b0,
            0,
            s0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S0 + B0) -> [b0, 0, s0, NULL]
        s0 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match95 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s0, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match95,
            b0,
            0,
            s0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + S0) -> [NULL, 0, s0, d15]
        s0 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match96 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match96,
            std::ptr::null_mut::<Node>(),
            0,
            s0,
            d15,
            kPositiveDisplacement,
        );
        // (S0 + D15) -> [NULL, 0, s0, d15]
        s0 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match97 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s0, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match97,
            std::ptr::null_mut::<Node>(),
            0,
            s0,
            d15,
            kPositiveDisplacement,
        );
        // (B0 + M2) -> [b0, 0, m2, NULL]
        m2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match98 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, m2),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match98,
            b0,
            0,
            m2,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (M2 + B0) -> [b0, 0, m2, NULL]
        m2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match99 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m2, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match99,
            b0,
            0,
            m2,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + M2) -> [NULL, 0, m2, d15]
        m2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match100 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, m2),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match100,
            std::ptr::null_mut::<Node>(),
            0,
            m2,
            d15,
            kPositiveDisplacement,
        );
        // (M2 + D15) -> [NULL, 0, m2, d15]
        m2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match101 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m2, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match101,
            std::ptr::null_mut::<Node>(),
            0,
            m2,
            d15,
            kPositiveDisplacement,
        );
        // (B0 + S1) -> [b0, 0, s1, NULL]
        s1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match102 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, s1),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match102,
            b0,
            0,
            s1,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S1 + B0) -> [b0, 0, s1, NULL]
        s1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match103 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s1, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match103,
            b0,
            0,
            s1,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + S1) -> [NULL, 0, s1, d15]
        s1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match104 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s1),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match104,
            std::ptr::null_mut::<Node>(),
            0,
            s1,
            d15,
            kPositiveDisplacement,
        );
        // (S1 + D15) -> [NULL, 0, s1, d15]
        s1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match105 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s1, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match105,
            std::ptr::null_mut::<Node>(),
            0,
            s1,
            d15,
            kPositiveDisplacement,
        );
        // (B0 + M4) -> [b0, 0, m4, NULL]
        m4 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m4,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match106 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, m4),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match106,
            b0,
            0,
            m4,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (M4 + B0) -> [b0, 0, m4, NULL]
        m4 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m4,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match107 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m4, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match107,
            b0,
            0,
            m4,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + M4) -> [NULL, 0, m4, d15]
        m4 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m4,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match108 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, m4),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match108,
            std::ptr::null_mut::<Node>(),
            0,
            m4,
            d15,
            kPositiveDisplacement,
        );
        // (M4 + D15) -> [NULL, 0, m4, d15]
        m4 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m4,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match109 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m4, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match109,
            std::ptr::null_mut::<Node>(),
            0,
            m4,
            d15,
            kPositiveDisplacement,
        );
        // (B0 + S2) -> [b0, 0, s2, NULL]
        s2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match110 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, s2),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match110,
            b0,
            0,
            s2,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S2 + B0) -> [b0, 0, s2, NULL]
        s2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match111 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s2, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match111,
            b0,
            0,
            s2,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + S2) -> [NULL, 0, s2, d15]
        s2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match112 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s2),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match112,
            std::ptr::null_mut::<Node>(),
            0,
            s2,
            d15,
            kPositiveDisplacement,
        );
        // (S2 + D15) -> [NULL, 0, s2, d15]
        s2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match113 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s2, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match113,
            std::ptr::null_mut::<Node>(),
            0,
            s2,
            d15,
            kPositiveDisplacement,
        );
        // (B0 + M8) -> [b0, 0, m8, NULL]
        m8 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m8,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match114 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, m8),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match114,
            b0,
            0,
            m8,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (M8 + B0) -> [b0, 0, m8, NULL]
        m8 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m8,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match115 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m8, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match115,
            b0,
            0,
            m8,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + M8) -> [NULL, 0, m8, d15]
        m8 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m8,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match116 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, m8),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match116,
            std::ptr::null_mut::<Node>(),
            0,
            m8,
            d15,
            kPositiveDisplacement,
        );
        // (M8 + D15) -> [NULL, 0, m8, d15]
        m8 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m8,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match117 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m8, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match117,
            std::ptr::null_mut::<Node>(),
            0,
            m8,
            d15,
            kPositiveDisplacement,
        );
        // (B0 + S3) -> [b0, 0, s3, NULL]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s3,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match118 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, s3),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match118,
            b0,
            0,
            s3,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S3 + B0) -> [b0, 0, s3, NULL]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s3,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match119 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match119,
            b0,
            0,
            s3,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + S3) -> [NULL, 0, s3, d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s3,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match120 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match120,
            std::ptr::null_mut::<Node>(),
            0,
            s3,
            d15,
            kPositiveDisplacement,
        );
        // (S3 + D15) -> [NULL, 0, s3, d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s3,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match121 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match121,
            std::ptr::null_mut::<Node>(),
            0,
            s3,
            d15,
            kPositiveDisplacement,
        );
        // (D15 + S3) + B0 -> [b0, 0, (D15 + S3), NULL]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match122 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, temp, b0),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match122,
            b0,
            0,
            temp,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (B0 + D15) + S3 -> [p1, 3, (B0 + D15), NULL]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match123 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, temp, s3),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match123,
            p1,
            3,
            temp,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S3 + B0) + D15 -> [NULL, 0, (S3 + B0), d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match124 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, temp, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match124,
            std::ptr::null_mut::<Node>(),
            0,
            temp,
            d15,
            kPositiveDisplacement,
        );
        // D15 + (S3 + B0) -> [NULL, 0, (S3 + B0), d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match125 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, temp),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match125,
            std::ptr::null_mut::<Node>(),
            0,
            temp,
            d15,
            kPositiveDisplacement,
        );
        // B0 + (D15 + S3) -> [b0, 0, (D15 + S3), NULL]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match126 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, temp),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match126,
            b0,
            0,
            temp,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // S3 + (B0 + D15) -> [p1, 3, (B0 + D15), NULL]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match127 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, temp),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match127,
            p1,
            3,
            temp,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // S3 + (B0 - D15) -> [p1, 3, (B0 - D15), NULL]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), sub_op, b0, d15);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match128 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, temp),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match128,
            p1,
            3,
            temp,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // B0 + (B1 - D15) -> [b0, 0, (B1 - D15), NULL]
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), sub_op, b1, d15);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match129 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, temp),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match129,
            b0,
            0,
            temp,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (B0 - D15) + S3 -> [p1, 3, temp, NULL]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), sub_op, b0, d15);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match130 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, temp, s3),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match130,
            p1,
            3,
            temp,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (B0 + B1) + D15 -> [NULL, 0, (B0 + B1), d15]
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, b1);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match131 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, temp, d15),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match131,
            std::ptr::null_mut::<Node>(),
            0,
            temp,
            d15,
            kPositiveDisplacement,
        );
        // D15 + (B0 + B1) -> [NULL, 0, (B0 + B1), d15]
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, b1);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match132 = BaseWithIndexAndDisplacementMatcher::<Int32AddMatcher>::compiler_new_Node_ptr_d5c67(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, temp),
        );
        CheckBaseWithIndexAndDisplacement::<i32, 27, 4, 406, 408, 410, 401>(
            &raw mut match132,
            std::ptr::null_mut::<Node>(),
            0,
            temp,
            d15,
            kPositiveDisplacement,
        );
    }
}

pub static NodeMatcherTest_ScaledWithOffset32Matcher_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeMatcherTest_ScaledWithOffset32Matcher_Test_test_info_() {
    *NodeMatcherTest_ScaledWithOffset32Matcher_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ece1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeMatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ScaledWithOffset32Matcher".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    57,
                );
                t_2.live()
            },
            GetTypeId_NodeMatcherTest(),
            SuiteApiResolver::<NodeMatcherTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                57,
            ),
            SuiteApiResolver::<NodeMatcherTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                57,
            ),
            unique_ptr_ece1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeMatcherTest_ScaledWithOffset32Matcher_Test>>(
                    TestFactoryImpl::<NodeMatcherTest_ScaledWithOffset32Matcher_Test>::internal_new_97e38(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeMatcherTest_ScaledWithOffset32Matcher_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeMatcherTest::dtor(this as *mut NodeMatcherTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTest_ScaledWithOffset64Matcher_Test {
    pub base: NodeMatcherTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTest_ScaledWithOffset64Matcher_Test_vtable {
    pub destroy: unsafe fn(*mut NodeMatcherTest_ScaledWithOffset64Matcher_Test),
    pub delete: unsafe fn(*mut NodeMatcherTest_ScaledWithOffset64Matcher_Test),
    pub SetUp: unsafe fn(*mut NodeMatcherTest_ScaledWithOffset64Matcher_Test),
    pub TearDown: unsafe fn(*mut NodeMatcherTest_ScaledWithOffset64Matcher_Test),
    pub TestBody: unsafe fn(*mut NodeMatcherTest_ScaledWithOffset64Matcher_Test),
    pub Setup:
        unsafe fn(*mut NodeMatcherTest_ScaledWithOffset64Matcher_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeMatcherTest_ScaledWithOffset64Matcher_Test_VTABLE: rt::Const<(
    rt::VTable<NodeMatcherTest_ScaledWithOffset64Matcher_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeMatcherTest_ScaledWithOffset64Matcher_Test_vtable {
        destroy: NodeMatcherTest_ScaledWithOffset64Matcher_Test::dtor,
        delete: |p0| unsafe {
            NodeMatcherTest_ScaledWithOffset64Matcher_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NodeMatcherTest_ScaledWithOffset64Matcher_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodeMatcherTest_ScaledWithOffset64Matcher_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeMatcherTest::ctor(this as *mut NodeMatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const NodeMatcherTest_ScaledWithOffset64Matcher_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TFGraph::SetStart(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::NewNode(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Start(GraphTest::common(this as *mut GraphTest), 0),
            ),
        );
        let d0_op = CommonOperatorBuilder::Int64Constant(GraphTest::common(this as *mut GraphTest), 0);
        let d0 = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), d0_op);
        let d1_op = CommonOperatorBuilder::Int64Constant(GraphTest::common(this as *mut GraphTest), 1);
        let d1 = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), d1_op);
        let d2_op = CommonOperatorBuilder::Int64Constant(GraphTest::common(this as *mut GraphTest), 2);
        let d2 = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), d2_op);
        let d3_op = CommonOperatorBuilder::Int64Constant(GraphTest::common(this as *mut GraphTest), 3);
        let d3 = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), d3_op);
        let d4_op = CommonOperatorBuilder::Int64Constant(GraphTest::common(this as *mut GraphTest), 4);
        let d4 = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), d4_op);
        let d5_op = CommonOperatorBuilder::Int64Constant(GraphTest::common(this as *mut GraphTest), 5);
        let d5 = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), d5_op);
        let d7_op = CommonOperatorBuilder::Int64Constant(GraphTest::common(this as *mut GraphTest), 7);
        let d7 = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), d7_op);
        let d8_op = CommonOperatorBuilder::Int64Constant(GraphTest::common(this as *mut GraphTest), 8);
        let d8 = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), d8_op);
        let d9_op = CommonOperatorBuilder::Int64Constant(GraphTest::common(this as *mut GraphTest), 9);
        let d9 = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), d9_op);
        let d15_op = CommonOperatorBuilder::Int64Constant(GraphTest::common(this as *mut GraphTest), 15);
        let d15 = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), d15_op);
        let d15_32_op = CommonOperatorBuilder::Int32Constant(GraphTest::common(this as *mut GraphTest), 15);
        let d15_32 = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), d15_32_op);
        let b0_op =
            CommonOperatorBuilder::Parameter(GraphTest::common(this as *mut GraphTest), 0, std::ptr::null::<i8>());
        let b0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            b0_op,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let b1_op =
            CommonOperatorBuilder::Parameter(GraphTest::common(this as *mut GraphTest), 1, std::ptr::null::<i8>());
        let b1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            b1_op,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let p1_op =
            CommonOperatorBuilder::Parameter(GraphTest::common(this as *mut GraphTest), 3, std::ptr::null::<i8>());
        let p1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            p1_op,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let a_op = MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest));
        let sub_op = MachineOperatorBuilder::Int64Sub(NodeMatcherTest::machine(this as *mut NodeMatcherTest));
        let m_op = MachineOperatorBuilder::Int64Mul(NodeMatcherTest::machine(this as *mut NodeMatcherTest));
        let mut m1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        let mut m2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        let mut m3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d3);
        let mut m4 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        let mut m5 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d5);
        TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d7);
        let mut m8 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        let mut m9 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d9);
        let s_op = MachineOperatorBuilder::Word64Shl(NodeMatcherTest::machine(this as *mut NodeMatcherTest));
        let mut s0 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        let mut s1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        let mut s2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        let mut s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let s4 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d4);
        let rep = StoreRepresentation::new(machine_representation::kWord32, kNoWriteBarrier);
        // 1 INPUT

        // Only relevant test dases is Checking for non-match.
        let match0 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(d15);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::matches(&raw const match0),
                ),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        1097,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"match0.matches()".as_ptr(),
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
        // 2 INPUT

        // (B0 + B1) -> [B0, 0, B1, NULL]
        let mut match1 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, b1),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match1,
            b1,
            0,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (B0 + D15) -> [NULL, 0, B0, D15]
        let mut match2 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match2,
            std::ptr::null_mut::<Node>(),
            0,
            b0,
            d15,
            kPositiveDisplacement,
        );
        let mut match2_32 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15_32),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match2_32,
            std::ptr::null_mut::<Node>(),
            0,
            b0,
            d15_32,
            kPositiveDisplacement,
        );
        // (D15 + B0) -> [NULL, 0, B0, D15]
        let mut match3 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match3,
            std::ptr::null_mut::<Node>(),
            0,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // (B0 + M1) -> [p1, 0, B0, NULL]
        let mut match4 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, m1),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match4,
            p1,
            0,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (M1 + B0) -> [p1, 0, B0, NULL]
        m1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        let mut match5 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m1, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match5,
            p1,
            0,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + M1) -> [P1, 0, NULL, D15]
        m1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        let mut match6 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, m1),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match6,
            p1,
            0,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (M1 + D15) -> [P1, 0, NULL, D15]
        m1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        let mut match7 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m1, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match7,
            p1,
            0,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + S0) -> [p1, 0, B0, NULL]
        let mut match8 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, s0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match8,
            p1,
            0,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S0 + B0) -> [p1, 0, B0, NULL]
        s0 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        let mut match9 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s0, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match9,
            p1,
            0,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + S0) -> [P1, 0, NULL, D15]
        s0 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        let mut match10 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match10,
            p1,
            0,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (S0 + D15) -> [P1, 0, NULL, D15]
        s0 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        let mut match11 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s0, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match11,
            p1,
            0,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + M2) -> [p1, 1, B0, NULL]
        let mut match12 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, m2),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match12,
            p1,
            1,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (M2 + B0) -> [p1, 1, B0, NULL]
        m2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        let mut match13 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m2, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match13,
            p1,
            1,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + M2) -> [P1, 1, NULL, D15]
        m2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        let mut match14 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, m2),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match14,
            p1,
            1,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (M2 + D15) -> [P1, 1, NULL, D15]
        m2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        let mut match15 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m2, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match15,
            p1,
            1,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + S1) -> [p1, 1, B0, NULL]
        let mut match16 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, s1),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match16,
            p1,
            1,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S1 + B0) -> [p1, 1, B0, NULL]
        s1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        let mut match17 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s1, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match17,
            p1,
            1,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + S1) -> [P1, 1, NULL, D15]
        s1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        let mut match18 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s1),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match18,
            p1,
            1,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (S1 + D15) -> [P1, 1, NULL, D15]
        s1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        let mut match19 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s1, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match19,
            p1,
            1,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + M4) -> [p1, 2, B0, NULL]
        let mut match20 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, m4),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match20,
            p1,
            2,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (M4 + B0) -> [p1, 2, B0, NULL]
        m4 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        let mut match21 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m4, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match21,
            p1,
            2,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + M4) -> [p1, 2, NULL, D15]
        m4 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        let mut match22 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, m4),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match22,
            p1,
            2,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (M4 + D15) -> [p1, 2, NULL, D15]
        m4 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        let mut match23 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m4, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match23,
            p1,
            2,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + S2) -> [p1, 2, B0, NULL]
        let mut match24 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, s2),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match24,
            p1,
            2,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S2 + B0) -> [p1, 2, B0, NULL]
        s2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        let mut match25 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s2, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match25,
            p1,
            2,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + S2) -> [p1, 2, NULL, D15]
        s2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        let mut match26 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s2),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match26,
            p1,
            2,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (S2 + D15) -> [p1, 2, NULL, D15]
        s2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        let mut match27 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s2, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match27,
            p1,
            2,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + M8) -> [p1, 2, B0, NULL]
        let mut match28 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, m8),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match28,
            p1,
            3,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (M8 + B0) -> [p1, 2, B0, NULL]
        m8 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        let mut match29 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m8, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match29,
            p1,
            3,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + M8) -> [p1, 2, NULL, D15]
        m8 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        let mut match30 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, m8),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match30,
            p1,
            3,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (M8 + D15) -> [p1, 2, NULL, D15]
        m8 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        let mut match31 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m8, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match31,
            p1,
            3,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + S3) -> [p1, 2, B0, NULL]
        let mut match32 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, s3),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match32,
            p1,
            3,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S3 + B0) -> [p1, 2, B0, NULL]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match33 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match33,
            p1,
            3,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + S3) -> [p1, 2, NULL, D15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match34 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match34,
            p1,
            3,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (S3 + D15) -> [p1, 2, NULL, D15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match35 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match35,
            p1,
            3,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // 2 INPUT - NEGATIVE CASES

        // (M3 + B1) -> [B0, 0, M3, NULL]
        let mut match36 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b1, m3),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match36,
            m3,
            0,
            b1,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S4 + B1) -> [B0, 0, S4, NULL]
        let mut match37 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b1, s4),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match37,
            s4,
            0,
            b1,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // 3 INPUT

        // (D15 + S3) + B0 -> [p1, 2, b0, d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match38 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                a_op,
                TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3),
                b0,
            ),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match38,
            p1,
            3,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // (B0 + D15) + S3 -> [p1, 2, b0, d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match39 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                a_op,
                TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15),
                s3,
            ),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match39,
            p1,
            3,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // (S3 + B0) + D15 -> [p1, 2, b0, d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match40 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                a_op,
                TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0),
                d15,
            ),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match40,
            p1,
            3,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // D15 + (S3 + B0) -> [p1, 2, b0, d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match41 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                a_op,
                d15,
                TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0),
            ),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match41,
            p1,
            3,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // B0 + (D15 + S3) -> [p1, 2, b0, d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match42 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                a_op,
                b0,
                TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3),
            ),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match42,
            p1,
            3,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // S3 + (B0 + D15) -> [p1, 2, b0, d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match43 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                a_op,
                s3,
                TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15),
            ),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match43,
            p1,
            3,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // 2 INPUT with non-power of 2 scale

        // (M3 + D15) -> [p1, 1, p1, D15]
        m3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d3);
        let mut match44 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m3, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match44,
            p1,
            1,
            p1,
            d15,
            kPositiveDisplacement,
        );
        // (M5 + D15) -> [p1, 2, p1, D15]
        m5 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d5);
        let mut match45 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m5, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match45,
            p1,
            2,
            p1,
            d15,
            kPositiveDisplacement,
        );
        // (M9 + D15) -> [p1, 3, p1, D15]
        m9 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d9);
        let mut match46 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m9, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match46,
            p1,
            3,
            p1,
            d15,
            kPositiveDisplacement,
        );
        // 3 INPUT negative cases: non-power of 2 scale but with a base

        // ((M3 + B0) + D15) -> [m3, 0, b0, D15]
        m3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d3);
        let mut temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m3, b0);
        let mut match47 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, temp, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match47,
            m3,
            0,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // (M3 + (B0 + D15)) -> [m3, 0, b0, D15]
        m3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, b0);
        let mut match48 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m3, temp),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match48,
            m3,
            0,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // ((B0 + M3) + D15) -> [m3, 0, b0, D15]
        m3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, m3);
        let mut match49 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, temp, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match49,
            m3,
            0,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // (M3 + (D15 + B0)) -> [m3, 0, b0, D15]
        m3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15);
        let mut match50 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m3, temp),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match50,
            m3,
            0,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // S3 + (B0 - D15) -> [p1, 2, b0, d15, true]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match51 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                a_op,
                s3,
                TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), sub_op, b0, d15),
            ),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match51,
            p1,
            3,
            b0,
            d15,
            kNegativeDisplacement,
        );
        // B0 + (B1 - D15) -> [p1, 2, b0, d15, true]
        let mut match52 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                a_op,
                b0,
                TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), sub_op, b1, d15),
            ),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match52,
            b1,
            0,
            b0,
            d15,
            kNegativeDisplacement,
        );
        // (B0 - D15) + S3 -> [p1, 2, b0, d15, true]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match53 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                a_op,
                TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), sub_op, b0, d15),
                s3,
            ),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match53,
            p1,
            3,
            b0,
            d15,
            kNegativeDisplacement,
        );
        // 4 INPUT - with addressing operand uses

        // (B0 + M1) -> [p1, 0, B0, NULL]
        m1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        let mut match54 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, m1),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match54,
            p1,
            0,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (M1 + B0) -> [p1, 0, B0, NULL]
        m1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        let mut match55 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m1, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match55,
            p1,
            0,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + M1) -> [P1, 0, NULL, D15]
        m1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        let mut match56 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, m1),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match56,
            p1,
            0,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (M1 + D15) -> [P1, 0, NULL, D15]
        m1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        let mut match57 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m1, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match57,
            p1,
            0,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + S0) -> [p1, 0, B0, NULL]
        s0 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s0,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        let mut match58 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, s0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match58,
            p1,
            0,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S0 + B0) -> [p1, 0, B0, NULL]
        s0 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s0,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        let mut match59 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s0, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match59,
            p1,
            0,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + S0) -> [P1, 0, NULL, D15]
        s0 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s0,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        let mut match60 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match60,
            p1,
            0,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (S0 + D15) -> [P1, 0, NULL, D15]
        s0 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s0,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        let mut match61 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s0, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match61,
            p1,
            0,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + M2) -> [p1, 1, B0, NULL]
        m2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        let mut match62 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, m2),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match62,
            p1,
            1,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (M2 + B0) -> [p1, 1, B0, NULL]
        m2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        let mut match63 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m2, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match63,
            p1,
            1,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + M2) -> [P1, 1, NULL, D15]
        m2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        let mut match64 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, m2),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match64,
            p1,
            1,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (M2 + D15) -> [P1, 1, NULL, D15]
        m2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        let mut match65 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m2, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match65,
            p1,
            1,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + S1) -> [p1, 1, B0, NULL]
        s1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        let mut match66 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, s1),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match66,
            p1,
            1,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S1 + B0) -> [p1, 1, B0, NULL]
        s1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        let mut match67 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s1, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match67,
            p1,
            1,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + S1) -> [P1, 1, NULL, D15]
        s1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        let mut match68 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s1),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match68,
            p1,
            1,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (S1 + D15) -> [P1, 1, NULL, D15]
        s1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        let mut match69 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s1, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match69,
            p1,
            1,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + M4) -> [p1, 2, B0, NULL]
        m4 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m4,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m4,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        let mut match70 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, m4),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match70,
            p1,
            2,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (M4 + B0) -> [p1, 2, B0, NULL]
        m4 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m4,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m4,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        let mut match71 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m4, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match71,
            p1,
            2,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + M4) -> [p1, 2, NULL, D15]
        m4 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m4,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m4,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        let mut match72 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, m4),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match72,
            p1,
            2,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (M4 + D15) -> [p1, 2, NULL, D15]
        m4 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m4,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m4,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        let mut match73 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m4, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match73,
            p1,
            2,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + S2) -> [p1, 2, B0, NULL]
        s2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        let mut match74 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, s2),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match74,
            p1,
            2,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S2 + B0) -> [p1, 2, B0, NULL]
        s2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        let mut match75 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s2, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match75,
            p1,
            2,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + S2) -> [p1, 2, NULL, D15]
        s2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        let mut match76 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s2),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match76,
            p1,
            2,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (S2 + D15) -> [p1, 2, NULL, D15]
        s2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        let mut match77 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s2, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match77,
            p1,
            2,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + M8) -> [p1, 2, B0, NULL]
        m8 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m8,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m8,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        let mut match78 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, m8),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match78,
            p1,
            3,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (M8 + B0) -> [p1, 2, B0, NULL]
        m8 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m8,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m8,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        let mut match79 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m8, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match79,
            p1,
            3,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + M8) -> [p1, 2, NULL, D15]
        m8 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m8,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m8,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        let mut match80 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, m8),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match80,
            p1,
            3,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (M8 + D15) -> [p1, 2, NULL, D15]
        m8 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m8,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m8,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        let mut match81 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m8, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match81,
            p1,
            3,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (B0 + S3) -> [p1, 2, B0, NULL]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s3,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s3,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        let mut match82 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, s3),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match82,
            p1,
            3,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S3 + B0) -> [p1, 2, B0, NULL]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s3,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s3,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        let mut match83 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match83,
            p1,
            3,
            b0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + S3) -> [p1, 2, NULL, D15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s3,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s3,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        let mut match84 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match84,
            p1,
            3,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (S3 + D15) -> [p1, 2, NULL, D15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s3,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s3,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        let mut match85 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match85,
            p1,
            3,
            std::ptr::null_mut::<Node>(),
            d15,
            kPositiveDisplacement,
        );
        // (D15 + S3) + B0 -> [p1, 2, b0, d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match86 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, temp, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match86,
            p1,
            3,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // (B0 + D15) + S3 -> [p1, 2, b0, d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match87 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, temp, s3),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match87,
            p1,
            3,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // (S3 + B0) + D15 -> [NULL, 0, (s3 + b0), d15]
        // Avoid changing simple addressing to complex addressing
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match88 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, temp, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match88,
            std::ptr::null_mut::<Node>(),
            0,
            temp,
            d15,
            kPositiveDisplacement,
        );
        // D15 + (S3 + B0) -> [NULL, 0, (s3 + b0), d15]
        // Avoid changing simple addressing to complex addressing
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match89 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, temp),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match89,
            std::ptr::null_mut::<Node>(),
            0,
            temp,
            d15,
            kPositiveDisplacement,
        );
        // B0 + (D15 + S3) -> [p1, 2, b0, d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match90 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, temp),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match90,
            p1,
            3,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // S3 + (B0 + D15) -> [p1, 2, b0, d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match91 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, temp),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match91,
            p1,
            3,
            b0,
            d15,
            kPositiveDisplacement,
        );
        // S3 + (B0 - D15) -> [p1, 2, b0, d15, true]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), sub_op, b0, d15);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match92 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, temp),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match92,
            p1,
            3,
            b0,
            d15,
            kNegativeDisplacement,
        );
        // B0 + (B1 - D15) -> [p1, 2, b0, d15, true]
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), sub_op, b1, d15);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match93 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, temp),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match93,
            b1,
            0,
            b0,
            d15,
            kNegativeDisplacement,
        );
        // (B0 - D15) + S3 -> [p1, 2, b0, d15, true]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), sub_op, b0, d15);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match94 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, temp, s3),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match94,
            p1,
            3,
            b0,
            d15,
            kNegativeDisplacement,
        );
        // (B0 + B1) + D15 -> [NULL, 0, (b0 + b1), d15]
        // Avoid changing simple addressing to complex addressing
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, b1);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match95 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, temp, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match95,
            std::ptr::null_mut::<Node>(),
            0,
            temp,
            d15,
            kPositiveDisplacement,
        );
        // D15 + (B0 + B1) -> [NULL, 0, (b0 + b1), d15]
        // Avoid changing simple addressing to complex addressing
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, b1);
        TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int64Add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match96 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, temp),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match96,
            std::ptr::null_mut::<Node>(),
            0,
            temp,
            d15,
            kPositiveDisplacement,
        );
        // 5 INPUT - with none-addressing operand uses

        // (B0 + M1) -> [b0, 0, m1, NULL]
        m1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match97 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, m1),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match97,
            b0,
            0,
            m1,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (M1 + B0) -> [b0, 0, m1, NULL]
        m1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match98 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m1, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match98,
            b0,
            0,
            m1,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + M1) -> [NULL, 0, m1, d15]
        m1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match99 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, m1),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match99,
            std::ptr::null_mut::<Node>(),
            0,
            m1,
            d15,
            kPositiveDisplacement,
        );
        // (M1 + D15) -> [NULL, 0, m1, d15]
        m1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match100 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m1, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match100,
            std::ptr::null_mut::<Node>(),
            0,
            m1,
            d15,
            kPositiveDisplacement,
        );
        // (B0 + S0) -> [b0, 0, s0, NULL]
        s0 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match101 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, s0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match101,
            b0,
            0,
            s0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S0 + B0) -> [b0, 0, s0, NULL]
        s0 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match102 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s0, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match102,
            b0,
            0,
            s0,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + S0) -> [NULL, 0, s0, d15]
        s0 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match103 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match103,
            std::ptr::null_mut::<Node>(),
            0,
            s0,
            d15,
            kPositiveDisplacement,
        );
        // (S0 + D15) -> [NULL, 0, s0, d15]
        s0 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match104 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s0, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match104,
            std::ptr::null_mut::<Node>(),
            0,
            s0,
            d15,
            kPositiveDisplacement,
        );
        // (B0 + M2) -> [b0, 0, m2, NULL]
        m2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match105 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, m2),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match105,
            b0,
            0,
            m2,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (M2 + B0) -> [b0, 0, m2, NULL]
        m2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match106 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m2, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match106,
            b0,
            0,
            m2,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + M2) -> [NULL, 0, m2, d15]
        m2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match107 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, m2),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match107,
            std::ptr::null_mut::<Node>(),
            0,
            m2,
            d15,
            kPositiveDisplacement,
        );
        // (M2 + D15) -> [NULL, 0, m2, d15]
        m2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match108 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m2, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match108,
            std::ptr::null_mut::<Node>(),
            0,
            m2,
            d15,
            kPositiveDisplacement,
        );
        // (B0 + S1) -> [b0, 0, s1, NULL]
        s1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match109 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, s1),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match109,
            b0,
            0,
            s1,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S1 + B0) -> [b0, 0, s1, NULL]
        s1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match110 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s1, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match110,
            b0,
            0,
            s1,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + S1) -> [NULL, 0, s1, d15]
        s1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match111 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s1),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match111,
            std::ptr::null_mut::<Node>(),
            0,
            s1,
            d15,
            kPositiveDisplacement,
        );
        // (S1 + D15) -> [NULL, 0, s1, d15]
        s1 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match112 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s1, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match112,
            std::ptr::null_mut::<Node>(),
            0,
            s1,
            d15,
            kPositiveDisplacement,
        );
        // (B0 + M4) -> [b0, 0, m4, NULL]
        m4 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m4,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match113 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, m4),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match113,
            b0,
            0,
            m4,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (M4 + B0) -> [b0, 0, m4, NULL]
        m4 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m4,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match114 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m4, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match114,
            b0,
            0,
            m4,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + M4) -> [NULL, 0, m4, d15]
        m4 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m4,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match115 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, m4),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match115,
            std::ptr::null_mut::<Node>(),
            0,
            m4,
            d15,
            kPositiveDisplacement,
        );
        // (M4 + D15) -> [NULL, 0, m4, d15]
        m4 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m4,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match116 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m4, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match116,
            std::ptr::null_mut::<Node>(),
            0,
            m4,
            d15,
            kPositiveDisplacement,
        );
        // (B0 + S2) -> [b0, 0, s2, NULL]
        s2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match117 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, s2),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match117,
            b0,
            0,
            s2,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S2 + B0) -> [b0, 0, s2, NULL]
        s2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match118 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s2, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match118,
            b0,
            0,
            s2,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + S2) -> [NULL, 0, s2, d15]
        s2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match119 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s2),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match119,
            std::ptr::null_mut::<Node>(),
            0,
            s2,
            d15,
            kPositiveDisplacement,
        );
        // (S2 + D15) -> [NULL, 0, s2, d15]
        s2 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match120 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s2, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match120,
            std::ptr::null_mut::<Node>(),
            0,
            s2,
            d15,
            kPositiveDisplacement,
        );
        // (B0 + M8) -> [b0, 0, m8, NULL]
        m8 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m8,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match121 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, m8),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match121,
            b0,
            0,
            m8,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (M8 + B0) -> [b0, 0, m8, NULL]
        m8 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m8,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match122 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m8, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match122,
            b0,
            0,
            m8,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + M8) -> [NULL, 0, m8, d15]
        m8 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m8,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match123 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, m8),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match123,
            std::ptr::null_mut::<Node>(),
            0,
            m8,
            d15,
            kPositiveDisplacement,
        );
        // (M8 + D15) -> [NULL, 0, m8, d15]
        m8 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m8,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match124 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, m8, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match124,
            std::ptr::null_mut::<Node>(),
            0,
            m8,
            d15,
            kPositiveDisplacement,
        );
        // (B0 + S3) -> [b0, 0, s3, NULL]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s3,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match125 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, s3),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match125,
            b0,
            0,
            s3,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S3 + B0) -> [b0, 0, s3, NULL]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s3,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match126 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match126,
            b0,
            0,
            s3,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (D15 + S3) -> [NULL, 0, s3, d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s3,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match127 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match127,
            std::ptr::null_mut::<Node>(),
            0,
            s3,
            d15,
            kPositiveDisplacement,
        );
        // (S3 + D15) -> [NULL, 0, s3, d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s3,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match128 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match128,
            std::ptr::null_mut::<Node>(),
            0,
            s3,
            d15,
            kPositiveDisplacement,
        );
        // (D15 + S3) + B0 -> [b0, 0, (D15 + S3), NULL]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match129 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, temp, b0),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match129,
            b0,
            0,
            temp,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (B0 + D15) + S3 -> [p1, 3, (B0 + D15), NULL]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match130 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, temp, s3),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match130,
            p1,
            3,
            temp,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (S3 + B0) + D15 -> [NULL, 0, (S3 + B0), d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match131 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, temp, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match131,
            std::ptr::null_mut::<Node>(),
            0,
            temp,
            d15,
            kPositiveDisplacement,
        );
        // D15 + (S3 + B0) -> [NULL, 0, (S3 + B0), d15]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match132 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, temp),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match132,
            std::ptr::null_mut::<Node>(),
            0,
            temp,
            d15,
            kPositiveDisplacement,
        );
        // B0 + (D15 + S3) -> [b0, 0, (D15 + S3), NULL]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match133 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, temp),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match133,
            b0,
            0,
            temp,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // S3 + (B0 + D15) -> [p1, 3, (B0 + D15), NULL]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match134 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, temp),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match134,
            p1,
            3,
            temp,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // S3 + (B0 - D15) -> [p1, 3, (B0 - D15), NULL]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), sub_op, b0, d15);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match135 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, s3, temp),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match135,
            p1,
            3,
            temp,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // B0 + (B1 - D15) -> [b0, 0, (B1 - D15), NULL]
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), sub_op, b1, d15);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match136 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, temp),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match136,
            b0,
            0,
            temp,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (B0 - D15) + S3 -> [p1, 3, temp, NULL]
        s3 = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), sub_op, b0, d15);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match137 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, temp, s3),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match137,
            p1,
            3,
            temp,
            std::ptr::null_mut::<Node>(),
            kPositiveDisplacement,
        );
        // (B0 + B1) + D15 -> [NULL, 0, (B0 + B1), d15]
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, b1);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match138 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, temp, d15),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match138,
            std::ptr::null_mut::<Node>(),
            0,
            temp,
            d15,
            kPositiveDisplacement,
        );
        // D15 + (B0 + B1) -> [NULL, 0, (B0 + B1), d15]
        temp = TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, b0, b1);
        TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match139 = BaseWithIndexAndDisplacementMatcher::<Int64AddMatcher>::compiler_new_Node_ptr_ff843(
            TFGraph::NewNode_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), a_op, d15, temp),
        );
        CheckBaseWithIndexAndDisplacement::<isize, 28, 5, 428, 430, 432, 421>(
            &raw mut match139,
            std::ptr::null_mut::<Node>(),
            0,
            temp,
            d15,
            kPositiveDisplacement,
        );
    }
}

pub static NodeMatcherTest_ScaledWithOffset64Matcher_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeMatcherTest_ScaledWithOffset64Matcher_Test_test_info_() {
    *NodeMatcherTest_ScaledWithOffset64Matcher_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b587);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeMatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ScaledWithOffset64Matcher".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1005,
                );
                t_2.live()
            },
            GetTypeId_NodeMatcherTest(),
            SuiteApiResolver::<NodeMatcherTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                1005,
            ),
            SuiteApiResolver::<NodeMatcherTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                1005,
            ),
            unique_ptr_b587::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeMatcherTest_ScaledWithOffset64Matcher_Test>>(
                    TestFactoryImpl::<NodeMatcherTest_ScaledWithOffset64Matcher_Test>::internal_new_82976(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeMatcherTest_ScaledWithOffset64Matcher_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeMatcherTest::dtor(this as *mut NodeMatcherTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTest_BranchMatcher_match_Test {
    pub base: NodeMatcherTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTest_BranchMatcher_match_Test_vtable {
    pub destroy: unsafe fn(*mut NodeMatcherTest_BranchMatcher_match_Test),
    pub delete: unsafe fn(*mut NodeMatcherTest_BranchMatcher_match_Test),
    pub SetUp: unsafe fn(*mut NodeMatcherTest_BranchMatcher_match_Test),
    pub TearDown: unsafe fn(*mut NodeMatcherTest_BranchMatcher_match_Test),
    pub TestBody: unsafe fn(*mut NodeMatcherTest_BranchMatcher_match_Test),
    pub Setup: unsafe fn(*mut NodeMatcherTest_BranchMatcher_match_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeMatcherTest_BranchMatcher_match_Test_VTABLE: rt::Const<(
    rt::VTable<NodeMatcherTest_BranchMatcher_match_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeMatcherTest_BranchMatcher_match_Test_vtable {
        destroy: NodeMatcherTest_BranchMatcher_match_Test::dtor,
        delete: |p0| unsafe {
            NodeMatcherTest_BranchMatcher_match_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NodeMatcherTest_BranchMatcher_match_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodeMatcherTest_BranchMatcher_match_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeMatcherTest::ctor(this as *mut NodeMatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const NodeMatcherTest_BranchMatcher_match_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let zero = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Int32Constant(GraphTest::common(this as *mut GraphTest), 0),
        );
        {
            let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Branch(
                    GraphTest::common(this as *mut GraphTest),
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            rt::local!(matcher, BranchMatcher);
            BranchMatcher::ctor(matcher, branch);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(BranchMatcher::Matched(matcher)),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            2021,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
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
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                    &raw mut gtest_ar,
                    c"branch".as_ptr(),
                    c"matcher.Branch()".as_ptr(),
                    &raw const branch,
                    &BranchMatcher::Branch(matcher),
                );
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2022,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                    &raw mut gtest_ar,
                    c"if_true".as_ptr(),
                    c"matcher.IfTrue()".as_ptr(),
                    &raw const if_true,
                    &BranchMatcher::IfTrue(matcher),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2023,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                    &raw mut gtest_ar,
                    c"if_false".as_ptr(),
                    c"matcher.IfFalse()".as_ptr(),
                    &raw const if_false,
                    &BranchMatcher::IfFalse(matcher),
                );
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2024,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_13.live(), a_12);
                    }
                }
            }
        }
        {
            let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Branch(
                    GraphTest::common(this as *mut GraphTest),
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            rt::local!(matcher, BranchMatcher);
            BranchMatcher::ctor(matcher, branch);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(BranchMatcher::Matched(matcher)),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_14, Message);
                        rt::temp!(t_17, basic_string<i8>);
                        rt::temp!(t_16, AssertHelper);
                        Message::ctor(t_14.p());
                        let a_15 = t_14.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_16.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            2032,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_17.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_17.live()
                            }),
                        );
                        AssertHelper::op_assign(t_16.live(), a_15);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                    &raw mut gtest_ar,
                    c"branch".as_ptr(),
                    c"matcher.Branch()".as_ptr(),
                    &raw const branch,
                    &BranchMatcher::Branch(matcher),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_18, Message);
                        rt::temp!(t_20, AssertHelper);
                        Message::ctor(t_18.p());
                        let a_19 = t_18.live() as *const Message;
                        AssertHelper::ctor(
                            t_20.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2033,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_20.live(), a_19);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                    &raw mut gtest_ar,
                    c"if_true".as_ptr(),
                    c"matcher.IfTrue()".as_ptr(),
                    &raw const if_true,
                    &BranchMatcher::IfTrue(matcher),
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_21, Message);
                        rt::temp!(t_23, AssertHelper);
                        Message::ctor(t_21.p());
                        let a_22 = t_21.live() as *const Message;
                        AssertHelper::ctor(
                            t_23.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2034,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_23.live(), a_22);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                    &raw mut gtest_ar,
                    c"if_false".as_ptr(),
                    c"matcher.IfFalse()".as_ptr(),
                    &raw const if_false,
                    &BranchMatcher::IfFalse(matcher),
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_24, Message);
                        rt::temp!(t_26, AssertHelper);
                        Message::ctor(t_24.p());
                        let a_25 = t_24.live() as *const Message;
                        AssertHelper::ctor(
                            t_26.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2035,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_26.live(), a_25);
                    }
                }
            }
        }
        {
            let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Branch(
                    GraphTest::common(this as *mut GraphTest),
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfValue(GraphTest::common(this as *mut GraphTest), 33, 0, branch_hint::kNone),
                branch,
            );
            rt::local!(matcher, BranchMatcher);
            BranchMatcher::ctor(matcher, branch);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(BranchMatcher::Matched(matcher)),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_27, Message);
                        rt::temp!(t_30, basic_string<i8>);
                        rt::temp!(t_29, AssertHelper);
                        Message::ctor(t_27.p());
                        let a_28 = t_27.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_29.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            2044,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_30.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_30.live()
                            }),
                        );
                        AssertHelper::op_assign(t_29.live(), a_28);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                    &raw mut gtest_ar,
                    c"branch".as_ptr(),
                    c"matcher.Branch()".as_ptr(),
                    &raw const branch,
                    &BranchMatcher::Branch(matcher),
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_31, Message);
                        rt::temp!(t_33, AssertHelper);
                        Message::ctor(t_31.p());
                        let a_32 = t_31.live() as *const Message;
                        AssertHelper::ctor(
                            t_33.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2045,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_33.live(), a_32);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                    &raw mut gtest_ar,
                    c"if_true".as_ptr(),
                    c"matcher.IfTrue()".as_ptr(),
                    &raw const if_true,
                    &BranchMatcher::IfTrue(matcher),
                );
                let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_34, Message);
                        rt::temp!(t_36, AssertHelper);
                        Message::ctor(t_34.p());
                        let a_35 = t_34.live() as *const Message;
                        AssertHelper::ctor(
                            t_36.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2046,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_36.live(), a_35);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                    &raw mut gtest_ar,
                    c"if_false".as_ptr(),
                    c"matcher.IfFalse()".as_ptr(),
                    &raw const if_false,
                    &BranchMatcher::IfFalse(matcher),
                );
                let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_37, Message);
                        rt::temp!(t_39, AssertHelper);
                        Message::ctor(t_37.p());
                        let a_38 = t_37.live() as *const Message;
                        AssertHelper::ctor(
                            t_39.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2047,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_39.live(), a_38);
                    }
                }
            }
        }
    }
}

pub static NodeMatcherTest_BranchMatcher_match_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeMatcherTest_BranchMatcher_match_Test_test_info_() {
    *NodeMatcherTest_BranchMatcher_match_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_ac74_8ac74);
            <basic_string<i8>>::ctor_0(t_1.p(), c"NodeMatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"BranchMatcher_match".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        2013,
                    );
                    t_2.live()
                },
                GetTypeId_NodeMatcherTest(),
                SuiteApiResolver::<NodeMatcherTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                    2013,
                ),
                SuiteApiResolver::<NodeMatcherTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                    2013,
                ),
                __Cr_unique_ptr_ac74_8ac74::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeMatcherTest_BranchMatcher_match_Test>>(
                        TestFactoryImpl::<NodeMatcherTest_BranchMatcher_match_Test>::internal_new_cd3c1(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl NodeMatcherTest_BranchMatcher_match_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeMatcherTest::dtor(this as *mut NodeMatcherTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTest_BranchMatcher_fail_Test {
    pub base: NodeMatcherTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTest_BranchMatcher_fail_Test_vtable {
    pub destroy: unsafe fn(*mut NodeMatcherTest_BranchMatcher_fail_Test),
    pub delete: unsafe fn(*mut NodeMatcherTest_BranchMatcher_fail_Test),
    pub SetUp: unsafe fn(*mut NodeMatcherTest_BranchMatcher_fail_Test),
    pub TearDown: unsafe fn(*mut NodeMatcherTest_BranchMatcher_fail_Test),
    pub TestBody: unsafe fn(*mut NodeMatcherTest_BranchMatcher_fail_Test),
    pub Setup: unsafe fn(*mut NodeMatcherTest_BranchMatcher_fail_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeMatcherTest_BranchMatcher_fail_Test_VTABLE: rt::Const<(
    rt::VTable<NodeMatcherTest_BranchMatcher_fail_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeMatcherTest_BranchMatcher_fail_Test_vtable {
        destroy: NodeMatcherTest_BranchMatcher_fail_Test::dtor,
        delete: |p0| unsafe {
            NodeMatcherTest_BranchMatcher_fail_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NodeMatcherTest_BranchMatcher_fail_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodeMatcherTest_BranchMatcher_fail_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeMatcherTest::ctor(this as *mut NodeMatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const NodeMatcherTest_BranchMatcher_fail_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let zero = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Int32Constant(GraphTest::common(this as *mut GraphTest), 0),
        );
        {
            let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Branch(
                    GraphTest::common(this as *mut GraphTest),
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            rt::local!(matcher, BranchMatcher);
            BranchMatcher::ctor(matcher, branch);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(BranchMatcher::Matched(matcher)),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            2060,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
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
        {
            let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Branch(
                    GraphTest::common(this as *mut GraphTest),
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            rt::local!(matcher, BranchMatcher);
            BranchMatcher::ctor(matcher, branch);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(BranchMatcher::Matched(matcher)),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            2068,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
        }
        {
            rt::local!(matcher, BranchMatcher);
            BranchMatcher::ctor(matcher, zero);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(BranchMatcher::Matched(matcher)),
                    expected_result: false,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_12, basic_string<i8>);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            2074,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_12.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_12.live()
                            }),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
        }
        let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Branch(
                GraphTest::common(this as *mut GraphTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            zero,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        {
            let mut gtest_are_: AssertionResultExpectation = {
                let mut t_13 = rt::room!(BranchMatcher);
                BranchMatcher::ctor(&raw mut t_13, branch);
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(BranchMatcher::Matched(&raw mut t_13)),
                    expected_result: true,
                }
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        2081,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"BranchMatcher(branch).Matched()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                let mut t_18 = rt::room!(BranchMatcher);
                BranchMatcher::ctor(&raw mut t_18, if_true);
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(BranchMatcher::Matched(&raw mut t_18)),
                    expected_result: false,
                }
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_22, basic_string<i8>);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        2082,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_22.p(),
                                &raw const gtest_are_.assertion_result,
                                c"BranchMatcher(if_true).Matched()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_22.live()
                        }),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                let mut t_23 = rt::room!(BranchMatcher);
                BranchMatcher::ctor(&raw mut t_23, if_false);
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(BranchMatcher::Matched(&raw mut t_23)),
                    expected_result: false,
                }
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_27, basic_string<i8>);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        2083,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_27.p(),
                                &raw const gtest_are_.assertion_result,
                                c"BranchMatcher(if_false).Matched()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_27.live()
                        }),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        let sw = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Switch(GraphTest::common(this as *mut GraphTest), 5),
            zero,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
            sw,
        );
        let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
            sw,
        );
        {
            let mut gtest_are_: AssertionResultExpectation = {
                let mut t_28 = rt::room!(BranchMatcher);
                BranchMatcher::ctor(&raw mut t_28, sw);
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(BranchMatcher::Matched(&raw mut t_28)),
                    expected_result: false,
                }
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        2090,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"BranchMatcher(sw).Matched()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                let mut t_33 = rt::room!(BranchMatcher);
                BranchMatcher::ctor(&raw mut t_33, if_true);
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(BranchMatcher::Matched(&raw mut t_33)),
                    expected_result: false,
                }
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_37, basic_string<i8>);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        2091,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_37.p(),
                                &raw const gtest_are_.assertion_result,
                                c"BranchMatcher(if_true).Matched()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_37.live()
                        }),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                let mut t_38 = rt::room!(BranchMatcher);
                BranchMatcher::ctor(&raw mut t_38, if_false);
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(BranchMatcher::Matched(&raw mut t_38)),
                    expected_result: false,
                }
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_39, Message);
                    rt::temp!(t_42, basic_string<i8>);
                    rt::temp!(t_41, AssertHelper);
                    Message::ctor(t_39.p());
                    let a_40 = t_39.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_41.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        2092,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_42.p(),
                                &raw const gtest_are_.assertion_result,
                                c"BranchMatcher(if_false).Matched()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_42.live()
                        }),
                    );
                    AssertHelper::op_assign(t_41.live(), a_40);
                }
            }
        }
        {
            let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Branch(
                    GraphTest::common(this as *mut GraphTest),
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let if_value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfValue(GraphTest::common(this as *mut GraphTest), 2, 0, branch_hint::kNone),
                branch,
            );
            rt::local!(matcher, BranchMatcher);
            BranchMatcher::ctor(matcher, branch);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(BranchMatcher::Matched(matcher)),
                    expected_result: false,
                };
                let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_43, Message);
                        rt::temp!(t_46, basic_string<i8>);
                        rt::temp!(t_45, AssertHelper);
                        Message::ctor(t_43.p());
                        let a_44 = t_43.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_45.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            2100,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_46.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_46.live()
                            }),
                        );
                        AssertHelper::op_assign(t_45.live(), a_44);
                    }
                }
            }
            {
                let mut gtest_are_: AssertionResultExpectation = {
                    let mut t_47 = rt::room!(BranchMatcher);
                    BranchMatcher::ctor(&raw mut t_47, if_true);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(BranchMatcher::Matched(&raw mut t_47)),
                        expected_result: false,
                    }
                };
                let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_48, Message);
                        rt::temp!(t_51, basic_string<i8>);
                        rt::temp!(t_50, AssertHelper);
                        Message::ctor(t_48.p());
                        let a_49 = t_48.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_50.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            2101,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_51.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"BranchMatcher(if_true).Matched()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_51.live()
                            }),
                        );
                        AssertHelper::op_assign(t_50.live(), a_49);
                    }
                }
            }
            {
                let mut gtest_are_: AssertionResultExpectation = {
                    let mut t_52 = rt::room!(BranchMatcher);
                    BranchMatcher::ctor(&raw mut t_52, if_value);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(BranchMatcher::Matched(&raw mut t_52)),
                        expected_result: false,
                    }
                };
                let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_53, Message);
                        rt::temp!(t_56, basic_string<i8>);
                        rt::temp!(t_55, AssertHelper);
                        Message::ctor(t_53.p());
                        let a_54 = t_53.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_55.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            2102,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_56.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"BranchMatcher(if_value).Matched()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_56.live()
                            }),
                        );
                        AssertHelper::op_assign(t_55.live(), a_54);
                    }
                }
            }
        }
    }
}

pub static NodeMatcherTest_BranchMatcher_fail_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeMatcherTest_BranchMatcher_fail_Test_test_info_() {
    *NodeMatcherTest_BranchMatcher_fail_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_7b31_c7b31);
            <basic_string<i8>>::ctor_0(t_1.p(), c"NodeMatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"BranchMatcher_fail".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        2053,
                    );
                    t_2.live()
                },
                GetTypeId_NodeMatcherTest(),
                SuiteApiResolver::<NodeMatcherTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                    2053,
                ),
                SuiteApiResolver::<NodeMatcherTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                    2053,
                ),
                __Cr_unique_ptr_7b31_c7b31::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeMatcherTest_BranchMatcher_fail_Test>>(
                        TestFactoryImpl::<NodeMatcherTest_BranchMatcher_fail_Test>::internal_new_70dcc(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl NodeMatcherTest_BranchMatcher_fail_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeMatcherTest::dtor(this as *mut NodeMatcherTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTest_DiamondMatcher_match_Test {
    pub base: NodeMatcherTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTest_DiamondMatcher_match_Test_vtable {
    pub destroy: unsafe fn(*mut NodeMatcherTest_DiamondMatcher_match_Test),
    pub delete: unsafe fn(*mut NodeMatcherTest_DiamondMatcher_match_Test),
    pub SetUp: unsafe fn(*mut NodeMatcherTest_DiamondMatcher_match_Test),
    pub TearDown: unsafe fn(*mut NodeMatcherTest_DiamondMatcher_match_Test),
    pub TestBody: unsafe fn(*mut NodeMatcherTest_DiamondMatcher_match_Test),
    pub Setup: unsafe fn(*mut NodeMatcherTest_DiamondMatcher_match_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeMatcherTest_DiamondMatcher_match_Test_VTABLE: rt::Const<(
    rt::VTable<NodeMatcherTest_DiamondMatcher_match_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeMatcherTest_DiamondMatcher_match_Test_vtable {
        destroy: NodeMatcherTest_DiamondMatcher_match_Test::dtor,
        delete: |p0| unsafe {
            NodeMatcherTest_DiamondMatcher_match_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NodeMatcherTest_DiamondMatcher_match_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodeMatcherTest_DiamondMatcher_match_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeMatcherTest::ctor(this as *mut NodeMatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const NodeMatcherTest_DiamondMatcher_match_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let zero = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Int32Constant(GraphTest::common(this as *mut GraphTest), 0),
        );
        {
            let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Branch(
                    GraphTest::common(this as *mut GraphTest),
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let merge = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
                if_true,
                if_false,
            );
            rt::local!(matcher, DiamondMatcher);
            DiamondMatcher::ctor(matcher, merge);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(DiamondMatcher::Matched(matcher)),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            2116,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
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
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                    &raw mut gtest_ar,
                    c"branch".as_ptr(),
                    c"matcher.Branch()".as_ptr(),
                    &raw const branch,
                    &DiamondMatcher::Branch(matcher),
                );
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2117,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                    &raw mut gtest_ar,
                    c"if_true".as_ptr(),
                    c"matcher.IfTrue()".as_ptr(),
                    &raw const if_true,
                    &DiamondMatcher::IfTrue(matcher),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2118,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                    &raw mut gtest_ar,
                    c"if_false".as_ptr(),
                    c"matcher.IfFalse()".as_ptr(),
                    &raw const if_false,
                    &DiamondMatcher::IfFalse(matcher),
                );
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2119,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_13.live(), a_12);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                    &raw mut gtest_ar,
                    c"merge".as_ptr(),
                    c"matcher.Merge()".as_ptr(),
                    &raw const merge,
                    &DiamondMatcher::Merge(matcher),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_14, Message);
                        rt::temp!(t_16, AssertHelper);
                        Message::ctor(t_14.p());
                        let a_15 = t_14.live() as *const Message;
                        AssertHelper::ctor(
                            t_16.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2120,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_16.live(), a_15);
                    }
                }
            }
        }
        {
            let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Branch(
                    GraphTest::common(this as *mut GraphTest),
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let merge = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
                if_true,
                if_false,
            );
            rt::local!(matcher, DiamondMatcher);
            DiamondMatcher::ctor(matcher, merge);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(DiamondMatcher::Matched(matcher)),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_17, Message);
                        rt::temp!(t_20, basic_string<i8>);
                        rt::temp!(t_19, AssertHelper);
                        Message::ctor(t_17.p());
                        let a_18 = t_17.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_19.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            2129,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_20.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_20.live()
                            }),
                        );
                        AssertHelper::op_assign(t_19.live(), a_18);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                    &raw mut gtest_ar,
                    c"branch".as_ptr(),
                    c"matcher.Branch()".as_ptr(),
                    &raw const branch,
                    &DiamondMatcher::Branch(matcher),
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_21, Message);
                        rt::temp!(t_23, AssertHelper);
                        Message::ctor(t_21.p());
                        let a_22 = t_21.live() as *const Message;
                        AssertHelper::ctor(
                            t_23.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2130,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_23.live(), a_22);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                    &raw mut gtest_ar,
                    c"if_true".as_ptr(),
                    c"matcher.IfTrue()".as_ptr(),
                    &raw const if_true,
                    &DiamondMatcher::IfTrue(matcher),
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_24, Message);
                        rt::temp!(t_26, AssertHelper);
                        Message::ctor(t_24.p());
                        let a_25 = t_24.live() as *const Message;
                        AssertHelper::ctor(
                            t_26.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2131,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_26.live(), a_25);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                    &raw mut gtest_ar,
                    c"if_false".as_ptr(),
                    c"matcher.IfFalse()".as_ptr(),
                    &raw const if_false,
                    &DiamondMatcher::IfFalse(matcher),
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_27, Message);
                        rt::temp!(t_29, AssertHelper);
                        Message::ctor(t_27.p());
                        let a_28 = t_27.live() as *const Message;
                        AssertHelper::ctor(
                            t_29.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2132,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_29.live(), a_28);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                    &raw mut gtest_ar,
                    c"merge".as_ptr(),
                    c"matcher.Merge()".as_ptr(),
                    &raw const merge,
                    &DiamondMatcher::Merge(matcher),
                );
                let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_30, Message);
                        rt::temp!(t_32, AssertHelper);
                        Message::ctor(t_30.p());
                        let a_31 = t_30.live() as *const Message;
                        AssertHelper::ctor(
                            t_32.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2133,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_32.live(), a_31);
                    }
                }
            }
        }
        {
            let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Branch(
                    GraphTest::common(this as *mut GraphTest),
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let merge = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
                if_false,
                if_true,
            );
            rt::local!(matcher, DiamondMatcher);
            DiamondMatcher::ctor(matcher, merge);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(DiamondMatcher::Matched(matcher)),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_33, Message);
                        rt::temp!(t_36, basic_string<i8>);
                        rt::temp!(t_35, AssertHelper);
                        Message::ctor(t_33.p());
                        let a_34 = t_33.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_35.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            2142,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_36.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_36.live()
                            }),
                        );
                        AssertHelper::op_assign(t_35.live(), a_34);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                    &raw mut gtest_ar,
                    c"branch".as_ptr(),
                    c"matcher.Branch()".as_ptr(),
                    &raw const branch,
                    &DiamondMatcher::Branch(matcher),
                );
                let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_37, Message);
                        rt::temp!(t_39, AssertHelper);
                        Message::ctor(t_37.p());
                        let a_38 = t_37.live() as *const Message;
                        AssertHelper::ctor(
                            t_39.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2143,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_39.live(), a_38);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                    &raw mut gtest_ar,
                    c"if_true".as_ptr(),
                    c"matcher.IfTrue()".as_ptr(),
                    &raw const if_true,
                    &DiamondMatcher::IfTrue(matcher),
                );
                let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_40, Message);
                        rt::temp!(t_42, AssertHelper);
                        Message::ctor(t_40.p());
                        let a_41 = t_40.live() as *const Message;
                        AssertHelper::ctor(
                            t_42.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2144,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_42.live(), a_41);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                    &raw mut gtest_ar,
                    c"if_false".as_ptr(),
                    c"matcher.IfFalse()".as_ptr(),
                    &raw const if_false,
                    &DiamondMatcher::IfFalse(matcher),
                );
                let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_43, Message);
                        rt::temp!(t_45, AssertHelper);
                        Message::ctor(t_43.p());
                        let a_44 = t_43.live() as *const Message;
                        AssertHelper::ctor(
                            t_45.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2145,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_45.live(), a_44);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                    &raw mut gtest_ar,
                    c"merge".as_ptr(),
                    c"matcher.Merge()".as_ptr(),
                    &raw const merge,
                    &DiamondMatcher::Merge(matcher),
                );
                let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_46, Message);
                        rt::temp!(t_48, AssertHelper);
                        Message::ctor(t_46.p());
                        let a_47 = t_46.live() as *const Message;
                        AssertHelper::ctor(
                            t_48.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2146,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_48.live(), a_47);
                    }
                }
            }
        }
    }
}

pub static NodeMatcherTest_DiamondMatcher_match_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeMatcherTest_DiamondMatcher_match_Test_test_info_() {
    *NodeMatcherTest_DiamondMatcher_match_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_2cad_e2cad);
            <basic_string<i8>>::ctor_0(t_1.p(), c"NodeMatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"DiamondMatcher_match".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        2107,
                    );
                    t_2.live()
                },
                GetTypeId_NodeMatcherTest(),
                SuiteApiResolver::<NodeMatcherTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                    2107,
                ),
                SuiteApiResolver::<NodeMatcherTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                    2107,
                ),
                __Cr_unique_ptr_2cad_e2cad::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeMatcherTest_DiamondMatcher_match_Test>>(
                        TestFactoryImpl::<NodeMatcherTest_DiamondMatcher_match_Test>::internal_new_af2ac(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl NodeMatcherTest_DiamondMatcher_match_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeMatcherTest::dtor(this as *mut NodeMatcherTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTest_DiamondMatcher_fail_Test {
    pub base: NodeMatcherTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTest_DiamondMatcher_fail_Test_vtable {
    pub destroy: unsafe fn(*mut NodeMatcherTest_DiamondMatcher_fail_Test),
    pub delete: unsafe fn(*mut NodeMatcherTest_DiamondMatcher_fail_Test),
    pub SetUp: unsafe fn(*mut NodeMatcherTest_DiamondMatcher_fail_Test),
    pub TearDown: unsafe fn(*mut NodeMatcherTest_DiamondMatcher_fail_Test),
    pub TestBody: unsafe fn(*mut NodeMatcherTest_DiamondMatcher_fail_Test),
    pub Setup: unsafe fn(*mut NodeMatcherTest_DiamondMatcher_fail_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeMatcherTest_DiamondMatcher_fail_Test_VTABLE: rt::Const<(
    rt::VTable<NodeMatcherTest_DiamondMatcher_fail_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeMatcherTest_DiamondMatcher_fail_Test_vtable {
        destroy: NodeMatcherTest_DiamondMatcher_fail_Test::dtor,
        delete: |p0| unsafe {
            NodeMatcherTest_DiamondMatcher_fail_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NodeMatcherTest_DiamondMatcher_fail_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodeMatcherTest_DiamondMatcher_fail_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeMatcherTest::ctor(this as *mut NodeMatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const NodeMatcherTest_DiamondMatcher_fail_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let zero = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Int32Constant(GraphTest::common(this as *mut GraphTest), 0),
        );
        {
            let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Branch(
                    GraphTest::common(this as *mut GraphTest),
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let if_value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfValue(GraphTest::common(this as *mut GraphTest), 1, 0, branch_hint::kNone),
                branch,
            );
            let merge = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
                if_true,
                if_value,
            );
            rt::local!(matcher, DiamondMatcher);
            DiamondMatcher::ctor(matcher, merge);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(DiamondMatcher::Matched(matcher)),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            2160,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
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
        {
            let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Branch(
                    GraphTest::common(this as *mut GraphTest),
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let if_value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfValue(GraphTest::common(this as *mut GraphTest), 1, 0, branch_hint::kNone),
                branch,
            );
            let merge = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
                if_false,
                if_value,
            );
            rt::local!(matcher, DiamondMatcher);
            DiamondMatcher::ctor(matcher, merge);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(DiamondMatcher::Matched(matcher)),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            2169,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
        }
        {
            let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Branch(
                    GraphTest::common(this as *mut GraphTest),
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let merge = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
                if_true,
                if_false,
            );
            rt::local!(matcher, DiamondMatcher);
            DiamondMatcher::ctor(matcher, merge);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(DiamondMatcher::Matched(matcher)),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_12, basic_string<i8>);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            2178,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_12.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_12.live()
                            }),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                    &raw mut gtest_ar,
                    c"branch".as_ptr(),
                    c"matcher.Branch()".as_ptr(),
                    &raw const branch,
                    &DiamondMatcher::Branch(matcher),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2179,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                    &raw mut gtest_ar,
                    c"if_true".as_ptr(),
                    c"matcher.IfTrue()".as_ptr(),
                    &raw const if_true,
                    &DiamondMatcher::IfTrue(matcher),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2180,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                    &raw mut gtest_ar,
                    c"if_false".as_ptr(),
                    c"matcher.IfFalse()".as_ptr(),
                    &raw const if_false,
                    &DiamondMatcher::IfFalse(matcher),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2181,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                    &raw mut gtest_ar,
                    c"merge".as_ptr(),
                    c"matcher.Merge()".as_ptr(),
                    &raw const merge,
                    &DiamondMatcher::Merge(matcher),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_22, Message);
                        rt::temp!(t_24, AssertHelper);
                        Message::ctor(t_22.p());
                        let a_23 = t_22.live() as *const Message;
                        AssertHelper::ctor(
                            t_24.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2182,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
            {
                let mut gtest_are_: AssertionResultExpectation = {
                    let mut t_25 = rt::room!(DiamondMatcher);
                    DiamondMatcher::ctor(&raw mut t_25, branch);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(DiamondMatcher::Matched(&raw mut t_25)),
                        expected_result: false,
                    }
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_26, Message);
                        rt::temp!(t_29, basic_string<i8>);
                        rt::temp!(t_28, AssertHelper);
                        Message::ctor(t_26.p());
                        let a_27 = t_26.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_28.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            2184,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_29.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"DiamondMatcher(branch).Matched()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_29.live()
                            }),
                        );
                        AssertHelper::op_assign(t_28.live(), a_27);
                    }
                }
            }
            {
                let mut gtest_are_: AssertionResultExpectation = {
                    let mut t_30 = rt::room!(DiamondMatcher);
                    DiamondMatcher::ctor(&raw mut t_30, if_true);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(DiamondMatcher::Matched(&raw mut t_30)),
                        expected_result: false,
                    }
                };
                let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_31, Message);
                        rt::temp!(t_34, basic_string<i8>);
                        rt::temp!(t_33, AssertHelper);
                        Message::ctor(t_31.p());
                        let a_32 = t_31.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_33.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            2185,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_34.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"DiamondMatcher(if_true).Matched()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_34.live()
                            }),
                        );
                        AssertHelper::op_assign(t_33.live(), a_32);
                    }
                }
            }
            {
                let mut gtest_are_: AssertionResultExpectation = {
                    let mut t_35 = rt::room!(DiamondMatcher);
                    DiamondMatcher::ctor(&raw mut t_35, if_false);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(DiamondMatcher::Matched(&raw mut t_35)),
                        expected_result: false,
                    }
                };
                let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_36, Message);
                        rt::temp!(t_39, basic_string<i8>);
                        rt::temp!(t_38, AssertHelper);
                        Message::ctor(t_36.p());
                        let a_37 = t_36.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_38.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            2186,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_39.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"DiamondMatcher(if_false).Matched()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_39.live()
                            }),
                        );
                        AssertHelper::op_assign(t_38.live(), a_37);
                    }
                }
            }
        }
        {
            let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Branch(
                    GraphTest::common(this as *mut GraphTest),
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let merge = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 3),
                if_true,
                if_false,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            rt::local!(matcher, DiamondMatcher);
            DiamondMatcher::ctor(matcher, merge);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(DiamondMatcher::Matched(matcher)),
                    expected_result: false,
                };
                let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_40, Message);
                        rt::temp!(t_43, basic_string<i8>);
                        rt::temp!(t_42, AssertHelper);
                        Message::ctor(t_40.p());
                        let a_41 = t_40.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_42.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            2196,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_43.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_43.live()
                            }),
                        );
                        AssertHelper::op_assign(t_42.live(), a_41);
                    }
                }
            }
        }
        {
            let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Branch(
                    GraphTest::common(this as *mut GraphTest),
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let if_false = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
            let merge = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
                if_true,
                if_false,
            );
            rt::local!(matcher, DiamondMatcher);
            DiamondMatcher::ctor(matcher, merge);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(DiamondMatcher::Matched(matcher)),
                    expected_result: false,
                };
                let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_44, Message);
                        rt::temp!(t_47, basic_string<i8>);
                        rt::temp!(t_46, AssertHelper);
                        Message::ctor(t_44.p());
                        let a_45 = t_44.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_46.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            2205,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_47.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_47.live()
                            }),
                        );
                        AssertHelper::op_assign(t_46.live(), a_45);
                    }
                }
            }
        }
        {
            let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Branch(
                    GraphTest::common(this as *mut GraphTest),
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_true = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
            let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let merge = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
                if_true,
                if_false,
            );
            rt::local!(matcher, DiamondMatcher);
            DiamondMatcher::ctor(matcher, merge);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(DiamondMatcher::Matched(matcher)),
                    expected_result: false,
                };
                let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_48, Message);
                        rt::temp!(t_51, basic_string<i8>);
                        rt::temp!(t_50, AssertHelper);
                        Message::ctor(t_48.p());
                        let a_49 = t_48.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_50.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            2214,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_51.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_51.live()
                            }),
                        );
                        AssertHelper::op_assign(t_50.live(), a_49);
                    }
                }
            }
        }
        {
            let branch1 = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Branch(
                    GraphTest::common(this as *mut GraphTest),
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let branch2 = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Branch(
                    GraphTest::common(this as *mut GraphTest),
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
                branch1,
            );
            let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
                branch2,
            );
            let merge = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
                if_true,
                if_false,
            );
            rt::local!(matcher, DiamondMatcher);
            DiamondMatcher::ctor(matcher, merge);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(DiamondMatcher::Matched(matcher)),
                    expected_result: false,
                };
                let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_52, Message);
                        rt::temp!(t_55, basic_string<i8>);
                        rt::temp!(t_54, AssertHelper);
                        Message::ctor(t_52.p());
                        let a_53 = t_52.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_54.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            2226,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_55.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_55.live()
                            }),
                        );
                        AssertHelper::op_assign(t_54.live(), a_53);
                    }
                }
            }
        }
    }
}

pub static NodeMatcherTest_DiamondMatcher_fail_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeMatcherTest_DiamondMatcher_fail_Test_test_info_() {
    *NodeMatcherTest_DiamondMatcher_fail_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_fe76);
            <basic_string<i8>>::ctor_0(t_1.p(), c"NodeMatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"DiamondMatcher_fail".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        2151,
                    );
                    t_2.live()
                },
                GetTypeId_NodeMatcherTest(),
                SuiteApiResolver::<NodeMatcherTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                    2151,
                ),
                SuiteApiResolver::<NodeMatcherTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                    2151,
                ),
                unique_ptr_fe76::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeMatcherTest_DiamondMatcher_fail_Test>>(
                        TestFactoryImpl::<NodeMatcherTest_DiamondMatcher_fail_Test>::internal_new_35c34(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl NodeMatcherTest_DiamondMatcher_fail_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeMatcherTest::dtor(this as *mut NodeMatcherTest); }
}
