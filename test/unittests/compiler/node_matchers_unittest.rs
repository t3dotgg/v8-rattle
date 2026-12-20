// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/node-matchers-unittest.cc

use crate::lib::memory::{
    UniquePtrNodeMatcherTestBranchMatcherFailTest, UniquePtrNodeMatcherTestBranchMatcherMatchTest,
    UniquePtrNodeMatcherTestDiamondMatcherFailTest, UniquePtrNodeMatcherTestDiamondMatcherMatchTest,
    UniquePtrNodeMatcherTestScaledWithOffset32MatcherTest, UniquePtrNodeMatcherTestScaledWithOffset64MatcherTest,
    allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder};
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder, StoreRepresentation};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{
    AddMatcher, BaseWithIndexAndDisplacement32Matcher, BaseWithIndexAndDisplacement64Matcher,
    BaseWithIndexAndDisplacementMatcher, BinopMatcher, BranchMatcher, DiamondMatcher, DisplacementMode, IntMatcher,
};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_node_matcher_test;
use crate::test_::unittests::test_utils::TestWithNativeContextAndZone;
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
pub struct NodeMatcherTest {
    pub base: GraphTest,
    pub machine: MachineOperatorBuilder,
}

impl NodeMatcherTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTest::construct(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) = rt::table!(NODE_MATCHER_TEST_VTABLE);
        MachineOperatorBuilder::construct(
            &raw mut (*this).machine,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::NO_FLAGS,
            AlignmentRequirements::full_unaligned_access_support(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphTest::destroy(this as *mut GraphTest); }

    #[inline]
    pub unsafe fn machine(this: *mut Self) -> *mut MachineOperatorBuilder { &raw mut (*this).machine }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTestVtable {
    pub destroy: unsafe fn(*mut NodeMatcherTest),
    pub delete: unsafe fn(*mut NodeMatcherTest),
    pub set_up: unsafe fn(*mut NodeMatcherTest),
    pub tear_down: unsafe fn(*mut NodeMatcherTest),
    pub test_body: unsafe fn(*mut NodeMatcherTest),
    pub setup: unsafe fn(*mut NodeMatcherTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_MATCHER_TEST_VTABLE: rt::Const<(rt::VTable<NodeMatcherTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeMatcherTestVtable {
        destroy: NodeMatcherTest::destroy,
        delete: |p0| unsafe {
            NodeMatcherTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn check_base_with_index_and_displacement<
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
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(BaseWithIndexAndDisplacementMatcher::<
                    AddMatcher<BinopMatcher<IntMatcher<T, N>, M>, K, L, N2, N2_2>,
                >::matches(matcher)),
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
                    TestPartResultType::NonFatalFailure,
                    string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                    35,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"matcher->matches()".as_ptr(),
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
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<*mut Node, *mut Node>(&raw mut gtest_ar, c"index".as_ptr(), c"matcher->index()".as_ptr(), &raw const index, &BaseWithIndexAndDisplacementMatcher::<AddMatcher<BinopMatcher<IntMatcher<T, N>, M>, K, L, N2, N2_2>>::index(matcher));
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
                    c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                    36,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"scale".as_ptr(), c"matcher->scale()".as_ptr(), &raw const scale, &BaseWithIndexAndDisplacementMatcher::<AddMatcher<BinopMatcher<IntMatcher<T, N>, M>, K, L, N2, N2_2>>::scale(matcher));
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
                    c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                    37,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<*mut Node, *mut Node>(
            &raw mut gtest_ar,
            c"base".as_ptr(),
            c"matcher->base()".as_ptr(),
            &raw const base,
            &BaseWithIndexAndDisplacementMatcher::<AddMatcher<BinopMatcher<IntMatcher<T, N>, M>, K, L, N2, N2_2>>::base(
                matcher,
            ),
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
                    c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                    38,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<*mut Node, *mut Node>(&raw mut gtest_ar, c"displacement".as_ptr(), c"matcher->displacement()".as_ptr(), &raw const displacement, &BaseWithIndexAndDisplacementMatcher::<AddMatcher<BinopMatcher<IntMatcher<T, N>, M>, K, L, N2, N2_2>>::displacement(matcher));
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
                    c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                    39,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<DisplacementMode, DisplacementMode>(&raw mut gtest_ar, c"displacement_mode".as_ptr(), c"matcher->displacement_mode()".as_ptr(), &raw const displacement_mode, &BaseWithIndexAndDisplacementMatcher::<AddMatcher<BinopMatcher<IntMatcher<T, N>, M>, K, L, N2, N2_2>>::displacement_mode(matcher));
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
                    c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                    40,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTestScaledWithOffset32MatcherTest {
    pub base: NodeMatcherTest,
}

impl NodeMatcherTestScaledWithOffset32MatcherTest {
    pub unsafe fn test_body(this: *mut Self) {
        TFGraph::set_start(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::new_node_2(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::start(GraphTest::common(this as *mut GraphTest), 0),
            ),
        );
        let d0_op = CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), 0);
        let d0 = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), d0_op);
        let d1_op = CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), 1);
        let d1 = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), d1_op);
        let d2_op = CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), 2);
        let d2 = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), d2_op);
        let d3_op = CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), 3);
        let d3 = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), d3_op);
        let d4_op = CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), 4);
        let d4 = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), d4_op);
        let d5_op = CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), 5);
        let d5 = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), d5_op);
        let d7_op = CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), 7);
        let d7 = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), d7_op);
        let d8_op = CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), 8);
        let d8 = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), d8_op);
        let d9_op = CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), 9);
        let d9 = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), d9_op);
        let d15_op = CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), 15);
        let d15 = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), d15_op);
        let b0_op =
            CommonOperatorBuilder::parameter(GraphTest::common(this as *mut GraphTest), 0, std::ptr::null::<i8>());
        let b0 = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            b0_op,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let b1_op =
            CommonOperatorBuilder::parameter(GraphTest::common(this as *mut GraphTest), 1, std::ptr::null::<i8>());
        let b1 = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            b1_op,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let p1_op =
            CommonOperatorBuilder::parameter(GraphTest::common(this as *mut GraphTest), 3, std::ptr::null::<i8>());
        let p1 = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            p1_op,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let a_op = MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest));
        let sub_op = MachineOperatorBuilder::int32_sub(NodeMatcherTest::machine(this as *mut NodeMatcherTest));
        let m_op = MachineOperatorBuilder::int32_mul(NodeMatcherTest::machine(this as *mut NodeMatcherTest));
        let mut m1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        let mut m2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        let m3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d3);
        let mut m4 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d5);
        TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d7);
        let mut m8 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d9);
        let s_op = MachineOperatorBuilder::word32_shl(NodeMatcherTest::machine(this as *mut NodeMatcherTest));
        let mut s0 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        let mut s1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        let mut s2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        let mut s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let s4 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d4);
        let rep = StoreRepresentation::new(MachineRepresentation::Word32, WriteBarrierKind::NoWriteBarrier);
        // 1 INPUT

        // Only relevant test dases is Checking for non-match.
        let match0 = BaseWithIndexAndDisplacement32Matcher::new(d15);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BaseWithIndexAndDisplacement32Matcher::matches(
                        &raw const match0
                    )),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                        146,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"match0.matches()".as_ptr(),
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
        // 2 INPUT

        // (B0 + B1) -> [B0, 0, B1, NULL]
        let mut match1 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            b1,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match1, b1, 0, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (B0 + D15) -> [NULL, 0, B0, D15]
        let mut match2 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match2, std::ptr::null_mut::<Node>(), 0, b0, d15, DisplacementMode::PositiveDisplacement);
        // (D15 + B0) -> [NULL, 0, B0, D15]
        let mut match3 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match3, std::ptr::null_mut::<Node>(), 0, b0, d15, DisplacementMode::PositiveDisplacement);
        // (B0 + M1) -> [p1, 0, B0, NULL]
        let mut match4 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            m1,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match4, p1, 0, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (M1 + B0) -> [p1, 0, B0, NULL]
        m1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        let mut match5 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m1,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match5, p1, 0, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + M1) -> [P1, 0, NULL, D15]
        m1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        let mut match6 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            m1,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match6, p1, 0, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (M1 + D15) -> [P1, 0, NULL, D15]
        m1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        let mut match7 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m1,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match7, p1, 0, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + S0) -> [p1, 0, B0, NULL]
        let mut match8 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            s0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match8, p1, 0, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S0 + B0) -> [p1, 0, B0, NULL]
        s0 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        let mut match9 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s0,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match9, p1, 0, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + S0) -> [P1, 0, NULL, D15]
        s0 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        let mut match10 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            s0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match10, p1, 0, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (S0 + D15) -> [P1, 0, NULL, D15]
        s0 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        let mut match11 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s0,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match11, p1, 0, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + M2) -> [p1, 1, B0, NULL]
        let mut match12 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            m2,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match12, p1, 1, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (M2 + B0) -> [p1, 1, B0, NULL]
        m2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        let mut match13 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m2,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match13, p1, 1, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + M2) -> [P1, 1, NULL, D15]
        m2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        let mut match14 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            m2,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match14, p1, 1, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (M2 + D15) -> [P1, 1, NULL, D15]
        m2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        let mut match15 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m2,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match15, p1, 1, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + S1) -> [p1, 1, B0, NULL]
        let mut match16 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            s1,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match16, p1, 1, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S1 + B0) -> [p1, 1, B0, NULL]
        s1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        let mut match17 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s1,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match17, p1, 1, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + S1) -> [P1, 1, NULL, D15]
        s1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        let mut match18 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            s1,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match18, p1, 1, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (S1 + D15) -> [P1, 1, NULL, D15]
        s1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        let mut match19 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s1,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match19, p1, 1, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + M4) -> [p1, 2, B0, NULL]
        let mut match20 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            m4,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match20, p1, 2, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (M4 + B0) -> [p1, 2, B0, NULL]
        m4 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        let mut match21 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m4,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match21, p1, 2, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + M4) -> [p1, 2, NULL, D15]
        m4 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        let mut match22 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            m4,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match22, p1, 2, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (M4 + D15) -> [p1, 2, NULL, D15]
        m4 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        let mut match23 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m4,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match23, p1, 2, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + S2) -> [p1, 2, B0, NULL]
        let mut match24 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            s2,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match24, p1, 2, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S2 + B0) -> [p1, 2, B0, NULL]
        s2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        let mut match25 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s2,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match25, p1, 2, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + S2) -> [p1, 2, NULL, D15]
        s2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        let mut match26 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            s2,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match26, p1, 2, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (S2 + D15) -> [p1, 2, NULL, D15]
        s2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        let mut match27 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s2,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match27, p1, 2, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + M8) -> [p1, 2, B0, NULL]
        let mut match28 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            m8,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match28, p1, 3, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (M8 + B0) -> [p1, 2, B0, NULL]
        m8 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        let mut match29 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m8,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match29, p1, 3, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + M8) -> [p1, 2, NULL, D15]
        m8 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        let mut match30 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            m8,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match30, p1, 3, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (M8 + D15) -> [p1, 2, NULL, D15]
        m8 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        let mut match31 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m8,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match31, p1, 3, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + S3) -> [p1, 2, B0, NULL]
        let mut match32 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            s3,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match32, p1, 3, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S3 + B0) -> [p1, 2, B0, NULL]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match33 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s3,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match33, p1, 3, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + S3) -> [p1, 2, NULL, D15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match34 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            s3,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match34, p1, 3, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (S3 + D15) -> [p1, 2, NULL, D15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match35 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s3,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match35, p1, 3, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // 2 INPUT - NEGATIVE CASES

        // (M3 + B1) -> [B0, 0, M3, NULL]
        let mut match36 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b1,
            m3,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match36, m3, 0, b1, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S4 + B1) -> [B0, 0, S4, NULL]
        let mut match37 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b1,
            s4,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match37, s4, 0, b1, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // 3 INPUT

        // (D15 + S3) + B0 -> [p1, 2, b0, d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match38 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3),
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match38, p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // (B0 + D15) + S3 -> [p1, 2, b0, d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match39 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15),
            s3,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match39, p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // (S3 + B0) + D15 -> [p1, 2, b0, d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match40 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0),
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match40, p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // D15 + (S3 + B0) -> [p1, 2, b0, d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match41 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0),
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match41, p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // B0 + (D15 + S3) -> [p1, 2, b0, d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match42 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3),
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match42, p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // S3 + (B0 + D15) -> [p1, 2, b0, d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match43 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s3,
            TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15),
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match43, p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // S3 + (B0 - D15) -> [p1, 2, b0, d15, true]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match44 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s3,
            TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), sub_op, b0, d15),
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match44, p1, 3, b0, d15, DisplacementMode::NegativeDisplacement);
        // B0 + (B1 - D15) -> [p1, 2, b0, d15, true]
        let mut match45 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), sub_op, b1, d15),
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match45, b1, 0, b0, d15, DisplacementMode::NegativeDisplacement);
        // (B0 - D15) + S3 -> [p1, 2, b0, d15, true]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match46 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), sub_op, b0, d15),
            s3,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match46, p1, 3, b0, d15, DisplacementMode::NegativeDisplacement);
        // 4 INPUT - with addressing operand uses

        // (B0 + M1) -> [p1, 0, B0, NULL]
        m1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        let mut match47 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            m1,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match47, p1, 0, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (M1 + B0) -> [p1, 0, B0, NULL]
        m1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        let mut match48 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m1,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match48, p1, 0, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + M1) -> [P1, 0, NULL, D15]
        m1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        let mut match49 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            m1,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match49, p1, 0, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (M1 + D15) -> [P1, 0, NULL, D15]
        m1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        let mut match50 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m1,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match50, p1, 0, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + S0) -> [p1, 0, B0, NULL]
        s0 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s0,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        let mut match51 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            s0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match51, p1, 0, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S0 + B0) -> [p1, 0, B0, NULL]
        s0 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s0,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        let mut match52 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s0,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match52, p1, 0, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + S0) -> [P1, 0, NULL, D15]
        s0 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s0,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        let mut match53 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            s0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match53, p1, 0, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (S0 + D15) -> [P1, 0, NULL, D15]
        s0 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s0,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        let mut match54 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s0,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match54, p1, 0, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + M2) -> [p1, 1, B0, NULL]
        m2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        let mut match55 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            m2,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match55, p1, 1, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (M2 + B0) -> [p1, 1, B0, NULL]
        m2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        let mut match56 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m2,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match56, p1, 1, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + M2) -> [P1, 1, NULL, D15]
        m2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        let mut match57 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            m2,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match57, p1, 1, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (M2 + D15) -> [P1, 1, NULL, D15]
        m2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        let mut match58 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m2,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match58, p1, 1, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + S1) -> [p1, 1, B0, NULL]
        s1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        let mut match59 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            s1,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match59, p1, 1, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S1 + B0) -> [p1, 1, B0, NULL]
        s1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        let mut match60 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s1,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match60, p1, 1, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + S1) -> [P1, 1, NULL, D15]
        s1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        let mut match61 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            s1,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match61, p1, 1, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (S1 + D15) -> [P1, 1, NULL, D15]
        s1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        let mut match62 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s1,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match62, p1, 1, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + M4) -> [p1, 2, B0, NULL]
        m4 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m4,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m4,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        let mut match63 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            m4,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match63, p1, 2, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (M4 + B0) -> [p1, 2, B0, NULL]
        m4 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m4,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m4,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        let mut match64 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m4,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match64, p1, 2, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + M4) -> [p1, 2, NULL, D15]
        m4 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m4,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m4,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        let mut match65 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            m4,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match65, p1, 2, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (M4 + D15) -> [p1, 2, NULL, D15]
        m4 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m4,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m4,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        let mut match66 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m4,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match66, p1, 2, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + S2) -> [p1, 2, B0, NULL]
        s2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        let mut match67 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            s2,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match67, p1, 2, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S2 + B0) -> [p1, 2, B0, NULL]
        s2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        let mut match68 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s2,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match68, p1, 2, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + S2) -> [p1, 2, NULL, D15]
        s2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        let mut match69 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            s2,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match69, p1, 2, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (S2 + D15) -> [p1, 2, NULL, D15]
        s2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        let mut match70 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s2,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match70, p1, 2, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + M8) -> [p1, 2, B0, NULL]
        m8 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m8,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m8,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        let mut match71 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            m8,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match71, p1, 3, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (M8 + B0) -> [p1, 2, B0, NULL]
        m8 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m8,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m8,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        let mut match72 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m8,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match72, p1, 3, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + M8) -> [p1, 2, NULL, D15]
        m8 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m8,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m8,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        let mut match73 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            m8,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match73, p1, 3, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (M8 + D15) -> [p1, 2, NULL, D15]
        m8 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m8,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m8,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        let mut match74 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m8,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match74, p1, 3, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + S3) -> [p1, 2, B0, NULL]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s3,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s3,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        let mut match75 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            s3,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match75, p1, 3, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S3 + B0) -> [p1, 2, B0, NULL]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s3,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s3,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        let mut match76 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s3,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match76, p1, 3, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + S3) -> [p1, 2, NULL, D15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s3,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s3,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        let mut match77 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            s3,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match77, p1, 3, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (S3 + D15) -> [p1, 2, NULL, D15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s3,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s3,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        let mut match78 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s3,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match78, p1, 3, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (D15 + S3) + B0 -> [p1, 2, b0, d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match79 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            temp,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match79, p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // (B0 + D15) + S3 -> [p1, 2, b0, d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match80 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            temp,
            s3,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match80, p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // (S3 + B0) + D15 -> [NULL, 0, (s3 + b0), d15]
        // Avoid changing simple addressing to complex addressing
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match81 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            temp,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match81, std::ptr::null_mut::<Node>(), 0, temp, d15, DisplacementMode::PositiveDisplacement);
        // D15 + (S3 + B0) -> [NULL, 0, (s3 + b0), d15]
        // Avoid changing simple addressing to complex addressing
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match82 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            temp,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match82, std::ptr::null_mut::<Node>(), 0, temp, d15, DisplacementMode::PositiveDisplacement);
        // B0 + (D15 + S3) -> [p1, 2, b0, d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match83 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            temp,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match83, p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // S3 + (B0 + D15) -> [p1, 2, b0, d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match84 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s3,
            temp,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match84, p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // S3 + (B0 - D15) -> [p1, 2, b0, d15, true]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), sub_op, b0, d15);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match85 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s3,
            temp,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match85, p1, 3, b0, d15, DisplacementMode::NegativeDisplacement);
        // B0 + (B1 - D15) -> [p1, 2, b0, d15, true]
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), sub_op, b1, d15);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match86 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            temp,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match86, b1, 0, b0, d15, DisplacementMode::NegativeDisplacement);
        // (B0 - D15) + S3 -> [p1, 2, b0, d15, true]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), sub_op, b0, d15);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match87 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            temp,
            s3,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match87, p1, 3, b0, d15, DisplacementMode::NegativeDisplacement);
        // (B0 + B1) + D15 -> [NULL, 0, (b0 + b1), d15]
        // Avoid changing simple addressing to complex addressing
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, b0, b1);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match88 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            temp,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match88, std::ptr::null_mut::<Node>(), 0, temp, d15, DisplacementMode::PositiveDisplacement);
        // D15 + (B0 + B1) -> [NULL, 0, (b0 + b1), d15]
        // Avoid changing simple addressing to complex addressing
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, b0, b1);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match89 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            temp,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match89, std::ptr::null_mut::<Node>(), 0, temp, d15, DisplacementMode::PositiveDisplacement);
        // 5 INPUT - with none-addressing operand uses

        // (B0 + M1) -> [b0, 0, m1, NULL]
        m1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match90 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            m1,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match90, b0, 0, m1, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (M1 + B0) -> [b0, 0, m1, NULL]
        m1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match91 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m1,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match91, b0, 0, m1, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + M1) -> [NULL, 0, m1, d15]
        m1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match92 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            m1,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match92, std::ptr::null_mut::<Node>(), 0, m1, d15, DisplacementMode::PositiveDisplacement);
        // (M1 + D15) -> [NULL, 0, m1, d15]
        m1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match93 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m1,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match93, std::ptr::null_mut::<Node>(), 0, m1, d15, DisplacementMode::PositiveDisplacement);
        // (B0 + S0) -> [b0, 0, s0, NULL]
        s0 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match94 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            s0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match94, b0, 0, s0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S0 + B0) -> [b0, 0, s0, NULL]
        s0 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match95 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s0,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match95, b0, 0, s0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + S0) -> [NULL, 0, s0, d15]
        s0 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match96 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            s0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match96, std::ptr::null_mut::<Node>(), 0, s0, d15, DisplacementMode::PositiveDisplacement);
        // (S0 + D15) -> [NULL, 0, s0, d15]
        s0 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match97 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s0,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match97, std::ptr::null_mut::<Node>(), 0, s0, d15, DisplacementMode::PositiveDisplacement);
        // (B0 + M2) -> [b0, 0, m2, NULL]
        m2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match98 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            m2,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match98, b0, 0, m2, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (M2 + B0) -> [b0, 0, m2, NULL]
        m2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match99 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m2,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match99, b0, 0, m2, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + M2) -> [NULL, 0, m2, d15]
        m2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match100 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            m2,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match100, std::ptr::null_mut::<Node>(), 0, m2, d15, DisplacementMode::PositiveDisplacement);
        // (M2 + D15) -> [NULL, 0, m2, d15]
        m2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match101 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m2,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match101, std::ptr::null_mut::<Node>(), 0, m2, d15, DisplacementMode::PositiveDisplacement);
        // (B0 + S1) -> [b0, 0, s1, NULL]
        s1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match102 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            s1,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match102, b0, 0, s1, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S1 + B0) -> [b0, 0, s1, NULL]
        s1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match103 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s1,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match103, b0, 0, s1, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + S1) -> [NULL, 0, s1, d15]
        s1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match104 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            s1,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match104, std::ptr::null_mut::<Node>(), 0, s1, d15, DisplacementMode::PositiveDisplacement);
        // (S1 + D15) -> [NULL, 0, s1, d15]
        s1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match105 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s1,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match105, std::ptr::null_mut::<Node>(), 0, s1, d15, DisplacementMode::PositiveDisplacement);
        // (B0 + M4) -> [b0, 0, m4, NULL]
        m4 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m4,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match106 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            m4,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match106, b0, 0, m4, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (M4 + B0) -> [b0, 0, m4, NULL]
        m4 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m4,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match107 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m4,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match107, b0, 0, m4, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + M4) -> [NULL, 0, m4, d15]
        m4 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m4,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match108 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            m4,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match108, std::ptr::null_mut::<Node>(), 0, m4, d15, DisplacementMode::PositiveDisplacement);
        // (M4 + D15) -> [NULL, 0, m4, d15]
        m4 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m4,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match109 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m4,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match109, std::ptr::null_mut::<Node>(), 0, m4, d15, DisplacementMode::PositiveDisplacement);
        // (B0 + S2) -> [b0, 0, s2, NULL]
        s2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match110 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            s2,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match110, b0, 0, s2, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S2 + B0) -> [b0, 0, s2, NULL]
        s2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match111 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s2,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match111, b0, 0, s2, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + S2) -> [NULL, 0, s2, d15]
        s2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match112 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            s2,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match112, std::ptr::null_mut::<Node>(), 0, s2, d15, DisplacementMode::PositiveDisplacement);
        // (S2 + D15) -> [NULL, 0, s2, d15]
        s2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match113 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s2,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match113, std::ptr::null_mut::<Node>(), 0, s2, d15, DisplacementMode::PositiveDisplacement);
        // (B0 + M8) -> [b0, 0, m8, NULL]
        m8 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m8,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match114 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            m8,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match114, b0, 0, m8, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (M8 + B0) -> [b0, 0, m8, NULL]
        m8 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m8,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match115 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m8,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match115, b0, 0, m8, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + M8) -> [NULL, 0, m8, d15]
        m8 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m8,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match116 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            m8,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match116, std::ptr::null_mut::<Node>(), 0, m8, d15, DisplacementMode::PositiveDisplacement);
        // (M8 + D15) -> [NULL, 0, m8, d15]
        m8 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m8,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match117 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m8,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match117, std::ptr::null_mut::<Node>(), 0, m8, d15, DisplacementMode::PositiveDisplacement);
        // (B0 + S3) -> [b0, 0, s3, NULL]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s3,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match118 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            s3,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match118, b0, 0, s3, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S3 + B0) -> [b0, 0, s3, NULL]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s3,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match119 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s3,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match119, b0, 0, s3, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + S3) -> [NULL, 0, s3, d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s3,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match120 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            s3,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match120, std::ptr::null_mut::<Node>(), 0, s3, d15, DisplacementMode::PositiveDisplacement);
        // (S3 + D15) -> [NULL, 0, s3, d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s3,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match121 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s3,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match121, std::ptr::null_mut::<Node>(), 0, s3, d15, DisplacementMode::PositiveDisplacement);
        // (D15 + S3) + B0 -> [b0, 0, (D15 + S3), NULL]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match122 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            temp,
            b0,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match122, b0, 0, temp, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (B0 + D15) + S3 -> [p1, 3, (B0 + D15), NULL]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match123 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            temp,
            s3,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match123, p1, 3, temp, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S3 + B0) + D15 -> [NULL, 0, (S3 + B0), d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match124 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            temp,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match124, std::ptr::null_mut::<Node>(), 0, temp, d15, DisplacementMode::PositiveDisplacement);
        // D15 + (S3 + B0) -> [NULL, 0, (S3 + B0), d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match125 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            temp,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match125, std::ptr::null_mut::<Node>(), 0, temp, d15, DisplacementMode::PositiveDisplacement);
        // B0 + (D15 + S3) -> [b0, 0, (D15 + S3), NULL]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match126 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            temp,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match126, b0, 0, temp, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // S3 + (B0 + D15) -> [p1, 3, (B0 + D15), NULL]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match127 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s3,
            temp,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match127, p1, 3, temp, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // S3 + (B0 - D15) -> [p1, 3, (B0 - D15), NULL]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), sub_op, b0, d15);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match128 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s3,
            temp,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match128, p1, 3, temp, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // B0 + (B1 - D15) -> [b0, 0, (B1 - D15), NULL]
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), sub_op, b1, d15);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match129 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            temp,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match129, b0, 0, temp, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (B0 - D15) + S3 -> [p1, 3, temp, NULL]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), sub_op, b0, d15);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match130 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            temp,
            s3,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match130, p1, 3, temp, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (B0 + B1) + D15 -> [NULL, 0, (B0 + B1), d15]
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, b0, b1);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match131 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            temp,
            d15,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match131, std::ptr::null_mut::<Node>(), 0, temp, d15, DisplacementMode::PositiveDisplacement);
        // D15 + (B0 + B1) -> [NULL, 0, (B0 + B1), d15]
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, b0, b1);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match132 = BaseWithIndexAndDisplacement32Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            temp,
        ));
        check_base_with_index_and_displacement::<
            i32,
            { IrOpcodeValue::Int32Constant as u32 },
            { MachineRepresentation::Word32 as u8 },
            { IrOpcodeValue::Int32Add as u32 },
            { IrOpcodeValue::Int32Sub as u32 },
            { IrOpcodeValue::Int32Mul as u32 },
            { IrOpcodeValue::Word32Shl as u32 },
        >(&raw mut match132, std::ptr::null_mut::<Node>(), 0, temp, d15, DisplacementMode::PositiveDisplacement);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"NodeMatcherTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ScaledWithOffset32Matcher".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 57)).0, get_type_id_node_matcher_test(), SuiteApiResolver::<NodeMatcherTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(), 57), SuiteApiResolver::<NodeMatcherTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(), 57), UniquePtrNodeMatcherTestScaledWithOffset32MatcherTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<NodeMatcherTestScaledWithOffset32MatcherTest>, UniquePtrNodeMatcherTestScaledWithOffset32MatcherTest>(TestFactoryImpl::<NodeMatcherTestScaledWithOffset32MatcherTest>::new_node_matcher_test_scaled_with_offset32_matcher_test())).0) as *mut TestFactoryBase)
    };
}

impl NodeMatcherTestScaledWithOffset32MatcherTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeMatcherTest::construct(this as *mut NodeMatcherTest);
        *(this as *mut *const rt::Table) = rt::table!(NODE_MATCHER_TEST_SCALED_WITH_OFFSET32_MATCHER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeMatcherTest::destroy(this as *mut NodeMatcherTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTestScaledWithOffset32MatcherTestVtable {
    pub destroy: unsafe fn(*mut NodeMatcherTestScaledWithOffset32MatcherTest),
    pub delete: unsafe fn(*mut NodeMatcherTestScaledWithOffset32MatcherTest),
    pub set_up: unsafe fn(*mut NodeMatcherTestScaledWithOffset32MatcherTest),
    pub tear_down: unsafe fn(*mut NodeMatcherTestScaledWithOffset32MatcherTest),
    pub test_body: unsafe fn(*mut NodeMatcherTestScaledWithOffset32MatcherTest),
    pub setup: unsafe fn(*mut NodeMatcherTestScaledWithOffset32MatcherTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_MATCHER_TEST_SCALED_WITH_OFFSET32_MATCHER_TEST_VTABLE: rt::Const<(
    rt::VTable<NodeMatcherTestScaledWithOffset32MatcherTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeMatcherTestScaledWithOffset32MatcherTestVtable {
        destroy: NodeMatcherTestScaledWithOffset32MatcherTest::destroy,
        delete: |p0| unsafe {
            NodeMatcherTestScaledWithOffset32MatcherTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodeMatcherTestScaledWithOffset32MatcherTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTestScaledWithOffset64MatcherTest {
    pub base: NodeMatcherTest,
}

impl NodeMatcherTestScaledWithOffset64MatcherTest {
    pub unsafe fn test_body(this: *mut Self) {
        TFGraph::set_start(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::new_node_2(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::start(GraphTest::common(this as *mut GraphTest), 0),
            ),
        );
        let d0_op = CommonOperatorBuilder::int64_constant(GraphTest::common(this as *mut GraphTest), 0);
        let d0 = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), d0_op);
        let d1_op = CommonOperatorBuilder::int64_constant(GraphTest::common(this as *mut GraphTest), 1);
        let d1 = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), d1_op);
        let d2_op = CommonOperatorBuilder::int64_constant(GraphTest::common(this as *mut GraphTest), 2);
        let d2 = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), d2_op);
        let d3_op = CommonOperatorBuilder::int64_constant(GraphTest::common(this as *mut GraphTest), 3);
        let d3 = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), d3_op);
        let d4_op = CommonOperatorBuilder::int64_constant(GraphTest::common(this as *mut GraphTest), 4);
        let d4 = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), d4_op);
        let d5_op = CommonOperatorBuilder::int64_constant(GraphTest::common(this as *mut GraphTest), 5);
        let d5 = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), d5_op);
        let d7_op = CommonOperatorBuilder::int64_constant(GraphTest::common(this as *mut GraphTest), 7);
        let d7 = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), d7_op);
        let d8_op = CommonOperatorBuilder::int64_constant(GraphTest::common(this as *mut GraphTest), 8);
        let d8 = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), d8_op);
        let d9_op = CommonOperatorBuilder::int64_constant(GraphTest::common(this as *mut GraphTest), 9);
        let d9 = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), d9_op);
        let d15_op = CommonOperatorBuilder::int64_constant(GraphTest::common(this as *mut GraphTest), 15);
        let d15 = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), d15_op);
        let d15_32_op = CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), 15);
        let d15_32 = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), d15_32_op);
        let b0_op =
            CommonOperatorBuilder::parameter(GraphTest::common(this as *mut GraphTest), 0, std::ptr::null::<i8>());
        let b0 = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            b0_op,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let b1_op =
            CommonOperatorBuilder::parameter(GraphTest::common(this as *mut GraphTest), 1, std::ptr::null::<i8>());
        let b1 = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            b1_op,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let p1_op =
            CommonOperatorBuilder::parameter(GraphTest::common(this as *mut GraphTest), 3, std::ptr::null::<i8>());
        let p1 = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            p1_op,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let a_op = MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest));
        let sub_op = MachineOperatorBuilder::int64_sub(NodeMatcherTest::machine(this as *mut NodeMatcherTest));
        let m_op = MachineOperatorBuilder::int64_mul(NodeMatcherTest::machine(this as *mut NodeMatcherTest));
        let mut m1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        let mut m2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        let mut m3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d3);
        let mut m4 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        let mut m5 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d5);
        TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d7);
        let mut m8 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        let mut m9 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d9);
        let s_op = MachineOperatorBuilder::word64_shl(NodeMatcherTest::machine(this as *mut NodeMatcherTest));
        let mut s0 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        let mut s1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        let mut s2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        let mut s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let s4 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d4);
        let rep = StoreRepresentation::new(MachineRepresentation::Word32, WriteBarrierKind::NoWriteBarrier);
        // 1 INPUT

        // Only relevant test dases is Checking for non-match.
        let match0 = BaseWithIndexAndDisplacement64Matcher::new(d15);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BaseWithIndexAndDisplacement64Matcher::matches(
                        &raw const match0
                    )),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                        1097,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"match0.matches()".as_ptr(),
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
        // 2 INPUT

        // (B0 + B1) -> [B0, 0, B1, NULL]
        let mut match1 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            b1,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match1, b1, 0, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (B0 + D15) -> [NULL, 0, B0, D15]
        let mut match2 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match2, std::ptr::null_mut::<Node>(), 0, b0, d15, DisplacementMode::PositiveDisplacement);
        let mut match2_32 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            d15_32,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(
            &raw mut match2_32, std::ptr::null_mut::<Node>(), 0, b0, d15_32, DisplacementMode::PositiveDisplacement
        );
        // (D15 + B0) -> [NULL, 0, B0, D15]
        let mut match3 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match3, std::ptr::null_mut::<Node>(), 0, b0, d15, DisplacementMode::PositiveDisplacement);
        // (B0 + M1) -> [p1, 0, B0, NULL]
        let mut match4 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            m1,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match4, p1, 0, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (M1 + B0) -> [p1, 0, B0, NULL]
        m1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        let mut match5 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m1,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match5, p1, 0, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + M1) -> [P1, 0, NULL, D15]
        m1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        let mut match6 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            m1,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match6, p1, 0, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (M1 + D15) -> [P1, 0, NULL, D15]
        m1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        let mut match7 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m1,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match7, p1, 0, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + S0) -> [p1, 0, B0, NULL]
        let mut match8 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            s0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match8, p1, 0, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S0 + B0) -> [p1, 0, B0, NULL]
        s0 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        let mut match9 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s0,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match9, p1, 0, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + S0) -> [P1, 0, NULL, D15]
        s0 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        let mut match10 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            s0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match10, p1, 0, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (S0 + D15) -> [P1, 0, NULL, D15]
        s0 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        let mut match11 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s0,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match11, p1, 0, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + M2) -> [p1, 1, B0, NULL]
        let mut match12 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            m2,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match12, p1, 1, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (M2 + B0) -> [p1, 1, B0, NULL]
        m2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        let mut match13 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m2,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match13, p1, 1, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + M2) -> [P1, 1, NULL, D15]
        m2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        let mut match14 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            m2,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match14, p1, 1, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (M2 + D15) -> [P1, 1, NULL, D15]
        m2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        let mut match15 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m2,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match15, p1, 1, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + S1) -> [p1, 1, B0, NULL]
        let mut match16 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            s1,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match16, p1, 1, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S1 + B0) -> [p1, 1, B0, NULL]
        s1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        let mut match17 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s1,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match17, p1, 1, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + S1) -> [P1, 1, NULL, D15]
        s1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        let mut match18 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            s1,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match18, p1, 1, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (S1 + D15) -> [P1, 1, NULL, D15]
        s1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        let mut match19 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s1,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match19, p1, 1, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + M4) -> [p1, 2, B0, NULL]
        let mut match20 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            m4,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match20, p1, 2, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (M4 + B0) -> [p1, 2, B0, NULL]
        m4 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        let mut match21 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m4,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match21, p1, 2, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + M4) -> [p1, 2, NULL, D15]
        m4 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        let mut match22 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            m4,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match22, p1, 2, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (M4 + D15) -> [p1, 2, NULL, D15]
        m4 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        let mut match23 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m4,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match23, p1, 2, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + S2) -> [p1, 2, B0, NULL]
        let mut match24 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            s2,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match24, p1, 2, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S2 + B0) -> [p1, 2, B0, NULL]
        s2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        let mut match25 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s2,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match25, p1, 2, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + S2) -> [p1, 2, NULL, D15]
        s2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        let mut match26 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            s2,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match26, p1, 2, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (S2 + D15) -> [p1, 2, NULL, D15]
        s2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        let mut match27 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s2,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match27, p1, 2, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + M8) -> [p1, 2, B0, NULL]
        let mut match28 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            m8,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match28, p1, 3, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (M8 + B0) -> [p1, 2, B0, NULL]
        m8 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        let mut match29 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m8,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match29, p1, 3, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + M8) -> [p1, 2, NULL, D15]
        m8 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        let mut match30 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            m8,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match30, p1, 3, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (M8 + D15) -> [p1, 2, NULL, D15]
        m8 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        let mut match31 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m8,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match31, p1, 3, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + S3) -> [p1, 2, B0, NULL]
        let mut match32 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            s3,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match32, p1, 3, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S3 + B0) -> [p1, 2, B0, NULL]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match33 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s3,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match33, p1, 3, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + S3) -> [p1, 2, NULL, D15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match34 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            s3,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match34, p1, 3, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (S3 + D15) -> [p1, 2, NULL, D15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match35 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s3,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match35, p1, 3, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // 2 INPUT - NEGATIVE CASES

        // (M3 + B1) -> [B0, 0, M3, NULL]
        let mut match36 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b1,
            m3,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match36, m3, 0, b1, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S4 + B1) -> [B0, 0, S4, NULL]
        let mut match37 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b1,
            s4,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match37, s4, 0, b1, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // 3 INPUT

        // (D15 + S3) + B0 -> [p1, 2, b0, d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match38 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3),
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match38, p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // (B0 + D15) + S3 -> [p1, 2, b0, d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match39 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15),
            s3,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match39, p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // (S3 + B0) + D15 -> [p1, 2, b0, d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match40 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0),
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match40, p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // D15 + (S3 + B0) -> [p1, 2, b0, d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match41 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0),
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match41, p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // B0 + (D15 + S3) -> [p1, 2, b0, d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match42 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3),
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match42, p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // S3 + (B0 + D15) -> [p1, 2, b0, d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match43 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s3,
            TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15),
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match43, p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // 2 INPUT with non-power of 2 scale

        // (M3 + D15) -> [p1, 1, p1, D15]
        m3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d3);
        let mut match44 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m3,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match44, p1, 1, p1, d15, DisplacementMode::PositiveDisplacement);
        // (M5 + D15) -> [p1, 2, p1, D15]
        m5 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d5);
        let mut match45 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m5,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match45, p1, 2, p1, d15, DisplacementMode::PositiveDisplacement);
        // (M9 + D15) -> [p1, 3, p1, D15]
        m9 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d9);
        let mut match46 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m9,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match46, p1, 3, p1, d15, DisplacementMode::PositiveDisplacement);
        // 3 INPUT negative cases: non-power of 2 scale but with a base

        // ((M3 + B0) + D15) -> [m3, 0, b0, D15]
        m3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d3);
        let mut temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, m3, b0);
        let mut match47 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            temp,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match47, m3, 0, b0, d15, DisplacementMode::PositiveDisplacement);
        // (M3 + (B0 + D15)) -> [m3, 0, b0, D15]
        m3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, d15, b0);
        let mut match48 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m3,
            temp,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match48, m3, 0, b0, d15, DisplacementMode::PositiveDisplacement);
        // ((B0 + M3) + D15) -> [m3, 0, b0, D15]
        m3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, b0, m3);
        let mut match49 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            temp,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match49, m3, 0, b0, d15, DisplacementMode::PositiveDisplacement);
        // (M3 + (D15 + B0)) -> [m3, 0, b0, D15]
        m3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15);
        let mut match50 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m3,
            temp,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match50, m3, 0, b0, d15, DisplacementMode::PositiveDisplacement);
        // S3 + (B0 - D15) -> [p1, 2, b0, d15, true]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match51 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s3,
            TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), sub_op, b0, d15),
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match51, p1, 3, b0, d15, DisplacementMode::NegativeDisplacement);
        // B0 + (B1 - D15) -> [p1, 2, b0, d15, true]
        let mut match52 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), sub_op, b1, d15),
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match52, b1, 0, b0, d15, DisplacementMode::NegativeDisplacement);
        // (B0 - D15) + S3 -> [p1, 2, b0, d15, true]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        let mut match53 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), sub_op, b0, d15),
            s3,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match53, p1, 3, b0, d15, DisplacementMode::NegativeDisplacement);
        // 4 INPUT - with addressing operand uses

        // (B0 + M1) -> [p1, 0, B0, NULL]
        m1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        let mut match54 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            m1,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match54, p1, 0, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (M1 + B0) -> [p1, 0, B0, NULL]
        m1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        let mut match55 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m1,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match55, p1, 0, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + M1) -> [P1, 0, NULL, D15]
        m1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        let mut match56 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            m1,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match56, p1, 0, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (M1 + D15) -> [P1, 0, NULL, D15]
        m1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m1,
            d0,
        );
        let mut match57 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m1,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match57, p1, 0, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + S0) -> [p1, 0, B0, NULL]
        s0 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s0,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        let mut match58 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            s0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match58, p1, 0, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S0 + B0) -> [p1, 0, B0, NULL]
        s0 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s0,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        let mut match59 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s0,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match59, p1, 0, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + S0) -> [P1, 0, NULL, D15]
        s0 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s0,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        let mut match60 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            s0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match60, p1, 0, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (S0 + D15) -> [P1, 0, NULL, D15]
        s0 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s0,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s0,
            d0,
        );
        let mut match61 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s0,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match61, p1, 0, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + M2) -> [p1, 1, B0, NULL]
        m2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        let mut match62 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            m2,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match62, p1, 1, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (M2 + B0) -> [p1, 1, B0, NULL]
        m2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        let mut match63 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m2,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match63, p1, 1, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + M2) -> [P1, 1, NULL, D15]
        m2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        let mut match64 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            m2,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match64, p1, 1, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (M2 + D15) -> [P1, 1, NULL, D15]
        m2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m2,
            d0,
        );
        let mut match65 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m2,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match65, p1, 1, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + S1) -> [p1, 1, B0, NULL]
        s1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        let mut match66 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            s1,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match66, p1, 1, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S1 + B0) -> [p1, 1, B0, NULL]
        s1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        let mut match67 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s1,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match67, p1, 1, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + S1) -> [P1, 1, NULL, D15]
        s1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        let mut match68 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            s1,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match68, p1, 1, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (S1 + D15) -> [P1, 1, NULL, D15]
        s1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s1,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s1,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s1,
            d0,
        );
        let mut match69 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s1,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match69, p1, 1, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + M4) -> [p1, 2, B0, NULL]
        m4 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m4,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m4,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        let mut match70 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            m4,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match70, p1, 2, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (M4 + B0) -> [p1, 2, B0, NULL]
        m4 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m4,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m4,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        let mut match71 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m4,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match71, p1, 2, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + M4) -> [p1, 2, NULL, D15]
        m4 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m4,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m4,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        let mut match72 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            m4,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match72, p1, 2, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (M4 + D15) -> [p1, 2, NULL, D15]
        m4 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m4,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m4,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m4,
            d0,
        );
        let mut match73 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m4,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match73, p1, 2, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + S2) -> [p1, 2, B0, NULL]
        s2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        let mut match74 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            s2,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match74, p1, 2, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S2 + B0) -> [p1, 2, B0, NULL]
        s2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        let mut match75 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s2,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match75, p1, 2, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + S2) -> [p1, 2, NULL, D15]
        s2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        let mut match76 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            s2,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match76, p1, 2, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (S2 + D15) -> [p1, 2, NULL, D15]
        s2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s2,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s2,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s2,
            d0,
        );
        let mut match77 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s2,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match77, p1, 2, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + M8) -> [p1, 2, B0, NULL]
        m8 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m8,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m8,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        let mut match78 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            m8,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match78, p1, 3, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (M8 + B0) -> [p1, 2, B0, NULL]
        m8 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m8,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m8,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        let mut match79 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m8,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match79, p1, 3, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + M8) -> [p1, 2, NULL, D15]
        m8 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m8,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m8,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        let mut match80 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            m8,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match80, p1, 3, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (M8 + D15) -> [p1, 2, NULL, D15]
        m8 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            m8,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            m8,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            m8,
            d0,
        );
        let mut match81 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m8,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match81, p1, 3, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (B0 + S3) -> [p1, 2, B0, NULL]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s3,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s3,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        let mut match82 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            s3,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match82, p1, 3, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S3 + B0) -> [p1, 2, B0, NULL]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s3,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s3,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        let mut match83 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s3,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match83, p1, 3, b0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + S3) -> [p1, 2, NULL, D15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s3,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s3,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        let mut match84 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            s3,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match84, p1, 3, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (S3 + D15) -> [p1, 2, NULL, D15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            s3,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            s3,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            s3,
            d0,
        );
        let mut match85 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s3,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match85, p1, 3, std::ptr::null_mut::<Node>(), d15, DisplacementMode::PositiveDisplacement);
        // (D15 + S3) + B0 -> [p1, 2, b0, d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match86 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            temp,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match86, p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // (B0 + D15) + S3 -> [p1, 2, b0, d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match87 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            temp,
            s3,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match87, p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // (S3 + B0) + D15 -> [NULL, 0, (s3 + b0), d15]
        // Avoid changing simple addressing to complex addressing
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match88 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            temp,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match88, std::ptr::null_mut::<Node>(), 0, temp, d15, DisplacementMode::PositiveDisplacement);
        // D15 + (S3 + B0) -> [NULL, 0, (s3 + b0), d15]
        // Avoid changing simple addressing to complex addressing
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match89 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            temp,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match89, std::ptr::null_mut::<Node>(), 0, temp, d15, DisplacementMode::PositiveDisplacement);
        // B0 + (D15 + S3) -> [p1, 2, b0, d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match90 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            temp,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match90, p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // S3 + (B0 + D15) -> [p1, 2, b0, d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match91 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s3,
            temp,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match91, p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // S3 + (B0 - D15) -> [p1, 2, b0, d15, true]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), sub_op, b0, d15);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match92 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s3,
            temp,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match92, p1, 3, b0, d15, DisplacementMode::NegativeDisplacement);
        // B0 + (B1 - D15) -> [p1, 2, b0, d15, true]
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), sub_op, b1, d15);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match93 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            temp,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match93, b1, 0, b0, d15, DisplacementMode::NegativeDisplacement);
        // (B0 - D15) + S3 -> [p1, 2, b0, d15, true]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), sub_op, b0, d15);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match94 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            temp,
            s3,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match94, p1, 3, b0, d15, DisplacementMode::NegativeDisplacement);
        // (B0 + B1) + D15 -> [NULL, 0, (b0 + b1), d15]
        // Avoid changing simple addressing to complex addressing
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, b0, b1);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match95 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            temp,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match95, std::ptr::null_mut::<Node>(), 0, temp, d15, DisplacementMode::PositiveDisplacement);
        // D15 + (B0 + B1) -> [NULL, 0, (b0 + b1), d15]
        // Avoid changing simple addressing to complex addressing
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, b0, b1);
        TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::load(NodeMatcherTest::machine(this as *mut NodeMatcherTest), MachineType::Int32()),
            temp,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            temp,
            d0,
            d0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int64_add(NodeMatcherTest::machine(this as *mut NodeMatcherTest)),
            temp,
            d0,
        );
        let mut match96 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            temp,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match96, std::ptr::null_mut::<Node>(), 0, temp, d15, DisplacementMode::PositiveDisplacement);
        // 5 INPUT - with none-addressing operand uses

        // (B0 + M1) -> [b0, 0, m1, NULL]
        m1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match97 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            m1,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match97, b0, 0, m1, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (M1 + B0) -> [b0, 0, m1, NULL]
        m1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match98 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m1,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match98, b0, 0, m1, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + M1) -> [NULL, 0, m1, d15]
        m1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match99 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            m1,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match99, std::ptr::null_mut::<Node>(), 0, m1, d15, DisplacementMode::PositiveDisplacement);
        // (M1 + D15) -> [NULL, 0, m1, d15]
        m1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d1);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match100 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m1,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match100, std::ptr::null_mut::<Node>(), 0, m1, d15, DisplacementMode::PositiveDisplacement);
        // (B0 + S0) -> [b0, 0, s0, NULL]
        s0 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match101 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            s0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match101, b0, 0, s0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S0 + B0) -> [b0, 0, s0, NULL]
        s0 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match102 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s0,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match102, b0, 0, s0, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + S0) -> [NULL, 0, s0, d15]
        s0 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match103 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            s0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match103, std::ptr::null_mut::<Node>(), 0, s0, d15, DisplacementMode::PositiveDisplacement);
        // (S0 + D15) -> [NULL, 0, s0, d15]
        s0 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d0);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match104 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s0,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match104, std::ptr::null_mut::<Node>(), 0, s0, d15, DisplacementMode::PositiveDisplacement);
        // (B0 + M2) -> [b0, 0, m2, NULL]
        m2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match105 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            m2,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match105, b0, 0, m2, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (M2 + B0) -> [b0, 0, m2, NULL]
        m2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match106 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m2,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match106, b0, 0, m2, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + M2) -> [NULL, 0, m2, d15]
        m2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match107 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            m2,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match107, std::ptr::null_mut::<Node>(), 0, m2, d15, DisplacementMode::PositiveDisplacement);
        // (M2 + D15) -> [NULL, 0, m2, d15]
        m2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d2);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match108 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m2,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match108, std::ptr::null_mut::<Node>(), 0, m2, d15, DisplacementMode::PositiveDisplacement);
        // (B0 + S1) -> [b0, 0, s1, NULL]
        s1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match109 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            s1,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match109, b0, 0, s1, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S1 + B0) -> [b0, 0, s1, NULL]
        s1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match110 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s1,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match110, b0, 0, s1, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + S1) -> [NULL, 0, s1, d15]
        s1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match111 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            s1,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match111, std::ptr::null_mut::<Node>(), 0, s1, d15, DisplacementMode::PositiveDisplacement);
        // (S1 + D15) -> [NULL, 0, s1, d15]
        s1 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d1);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match112 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s1,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match112, std::ptr::null_mut::<Node>(), 0, s1, d15, DisplacementMode::PositiveDisplacement);
        // (B0 + M4) -> [b0, 0, m4, NULL]
        m4 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m4,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match113 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            m4,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match113, b0, 0, m4, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (M4 + B0) -> [b0, 0, m4, NULL]
        m4 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m4,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match114 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m4,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match114, b0, 0, m4, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + M4) -> [NULL, 0, m4, d15]
        m4 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m4,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match115 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            m4,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match115, std::ptr::null_mut::<Node>(), 0, m4, d15, DisplacementMode::PositiveDisplacement);
        // (M4 + D15) -> [NULL, 0, m4, d15]
        m4 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d4);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m4,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match116 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m4,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match116, std::ptr::null_mut::<Node>(), 0, m4, d15, DisplacementMode::PositiveDisplacement);
        // (B0 + S2) -> [b0, 0, s2, NULL]
        s2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match117 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            s2,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match117, b0, 0, s2, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S2 + B0) -> [b0, 0, s2, NULL]
        s2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match118 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s2,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match118, b0, 0, s2, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + S2) -> [NULL, 0, s2, d15]
        s2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match119 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            s2,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match119, std::ptr::null_mut::<Node>(), 0, s2, d15, DisplacementMode::PositiveDisplacement);
        // (S2 + D15) -> [NULL, 0, s2, d15]
        s2 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d2);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s2,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match120 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s2,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match120, std::ptr::null_mut::<Node>(), 0, s2, d15, DisplacementMode::PositiveDisplacement);
        // (B0 + M8) -> [b0, 0, m8, NULL]
        m8 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m8,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match121 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            m8,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match121, b0, 0, m8, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (M8 + B0) -> [b0, 0, m8, NULL]
        m8 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m8,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match122 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m8,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match122, b0, 0, m8, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + M8) -> [NULL, 0, m8, d15]
        m8 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m8,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match123 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            m8,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match123, std::ptr::null_mut::<Node>(), 0, m8, d15, DisplacementMode::PositiveDisplacement);
        // (M8 + D15) -> [NULL, 0, m8, d15]
        m8 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), m_op, p1, d8);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            m8,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match124 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            m8,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match124, std::ptr::null_mut::<Node>(), 0, m8, d15, DisplacementMode::PositiveDisplacement);
        // (B0 + S3) -> [b0, 0, s3, NULL]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s3,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match125 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            s3,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match125, b0, 0, s3, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S3 + B0) -> [b0, 0, s3, NULL]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s3,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match126 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s3,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match126, b0, 0, s3, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (D15 + S3) -> [NULL, 0, s3, d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s3,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match127 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            s3,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match127, std::ptr::null_mut::<Node>(), 0, s3, d15, DisplacementMode::PositiveDisplacement);
        // (S3 + D15) -> [NULL, 0, s3, d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            s3,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match128 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s3,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match128, std::ptr::null_mut::<Node>(), 0, s3, d15, DisplacementMode::PositiveDisplacement);
        // (D15 + S3) + B0 -> [b0, 0, (D15 + S3), NULL]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match129 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            temp,
            b0,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match129, b0, 0, temp, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (B0 + D15) + S3 -> [p1, 3, (B0 + D15), NULL]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match130 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            temp,
            s3,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match130, p1, 3, temp, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (S3 + B0) + D15 -> [NULL, 0, (S3 + B0), d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match131 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            temp,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match131, std::ptr::null_mut::<Node>(), 0, temp, d15, DisplacementMode::PositiveDisplacement);
        // D15 + (S3 + B0) -> [NULL, 0, (S3 + B0), d15]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, s3, b0);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match132 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            temp,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match132, std::ptr::null_mut::<Node>(), 0, temp, d15, DisplacementMode::PositiveDisplacement);
        // B0 + (D15 + S3) -> [b0, 0, (D15 + S3), NULL]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, d15, s3);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match133 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            temp,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match133, b0, 0, temp, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // S3 + (B0 + D15) -> [p1, 3, (B0 + D15), NULL]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, b0, d15);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match134 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s3,
            temp,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match134, p1, 3, temp, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // S3 + (B0 - D15) -> [p1, 3, (B0 - D15), NULL]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), sub_op, b0, d15);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match135 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            s3,
            temp,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match135, p1, 3, temp, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // B0 + (B1 - D15) -> [b0, 0, (B1 - D15), NULL]
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), sub_op, b1, d15);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match136 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            b0,
            temp,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match136, b0, 0, temp, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (B0 - D15) + S3 -> [p1, 3, temp, NULL]
        s3 = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), s_op, p1, d3);
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), sub_op, b0, d15);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match137 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            temp,
            s3,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match137, p1, 3, temp, std::ptr::null_mut::<Node>(), DisplacementMode::PositiveDisplacement);
        // (B0 + B1) + D15 -> [NULL, 0, (B0 + B1), d15]
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, b0, b1);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match138 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            temp,
            d15,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match138, std::ptr::null_mut::<Node>(), 0, temp, d15, DisplacementMode::PositiveDisplacement);
        // D15 + (B0 + B1) -> [NULL, 0, (B0 + B1), d15]
        temp = TFGraph::new_node_node_operator_node(GraphTest::graph(this as *mut GraphTest), a_op, b0, b1);
        TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::store(NodeMatcherTest::machine(this as *mut NodeMatcherTest), rep),
            b0,
            d0,
            temp,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let mut match139 = BaseWithIndexAndDisplacement64Matcher::new(TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            a_op,
            d15,
            temp,
        ));
        check_base_with_index_and_displacement::<
            isize,
            { IrOpcodeValue::Int64Constant as u32 },
            { MachineRepresentation::Word64 as u8 },
            { IrOpcodeValue::Int64Add as u32 },
            { IrOpcodeValue::Int64Sub as u32 },
            { IrOpcodeValue::Int64Mul as u32 },
            { IrOpcodeValue::Word64Shl as u32 },
        >(&raw mut match139, std::ptr::null_mut::<Node>(), 0, temp, d15, DisplacementMode::PositiveDisplacement);
    }
}

pub static NODE_MATCHER_TEST_SCALED_WITH_OFFSET64_MATCHER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_matcher_test_scaled_with_offset64_matcher_test_test_info() {
    *NODE_MATCHER_TEST_SCALED_WITH_OFFSET64_MATCHER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"NodeMatcherTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ScaledWithOffset64Matcher".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1005)).0, get_type_id_node_matcher_test(), SuiteApiResolver::<NodeMatcherTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(), 1005), SuiteApiResolver::<NodeMatcherTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(), 1005), UniquePtrNodeMatcherTestScaledWithOffset64MatcherTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<NodeMatcherTestScaledWithOffset64MatcherTest>, UniquePtrNodeMatcherTestScaledWithOffset64MatcherTest>(TestFactoryImpl::<NodeMatcherTestScaledWithOffset64MatcherTest>::new_node_matcher_test_scaled_with_offset64_matcher_test())).0) as *mut TestFactoryBase)
    };
}

impl NodeMatcherTestScaledWithOffset64MatcherTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeMatcherTest::construct(this as *mut NodeMatcherTest);
        *(this as *mut *const rt::Table) = rt::table!(NODE_MATCHER_TEST_SCALED_WITH_OFFSET64_MATCHER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeMatcherTest::destroy(this as *mut NodeMatcherTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTestScaledWithOffset64MatcherTestVtable {
    pub destroy: unsafe fn(*mut NodeMatcherTestScaledWithOffset64MatcherTest),
    pub delete: unsafe fn(*mut NodeMatcherTestScaledWithOffset64MatcherTest),
    pub set_up: unsafe fn(*mut NodeMatcherTestScaledWithOffset64MatcherTest),
    pub tear_down: unsafe fn(*mut NodeMatcherTestScaledWithOffset64MatcherTest),
    pub test_body: unsafe fn(*mut NodeMatcherTestScaledWithOffset64MatcherTest),
    pub setup: unsafe fn(*mut NodeMatcherTestScaledWithOffset64MatcherTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_MATCHER_TEST_SCALED_WITH_OFFSET64_MATCHER_TEST_VTABLE: rt::Const<(
    rt::VTable<NodeMatcherTestScaledWithOffset64MatcherTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeMatcherTestScaledWithOffset64MatcherTestVtable {
        destroy: NodeMatcherTestScaledWithOffset64MatcherTest::destroy,
        delete: |p0| unsafe {
            NodeMatcherTestScaledWithOffset64MatcherTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodeMatcherTestScaledWithOffset64MatcherTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTestBranchMatcherMatchTest {
    pub base: NodeMatcherTest,
}

impl NodeMatcherTestBranchMatcherMatchTest {
    pub unsafe fn test_body(this: *mut Self) {
        let zero = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), 0),
        );
        {
            let branch = TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::branch(
                    GraphTest::common(this as *mut GraphTest),
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_true = TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let if_false = TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            rt::local!(matcher = BranchMatcher::construct(branch));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(BranchMatcher::matched(matcher)),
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
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                            2021,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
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
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"branch".as_ptr(),
                    c"matcher.Branch()".as_ptr(),
                    &raw const branch,
                    &BranchMatcher::branch(matcher),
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2022,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"if_true".as_ptr(),
                    c"matcher.IfTrue()".as_ptr(),
                    &raw const if_true,
                    &BranchMatcher::if_true(matcher),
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2023,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"if_false".as_ptr(),
                    c"matcher.IfFalse()".as_ptr(),
                    &raw const if_false,
                    &BranchMatcher::if_false(matcher),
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2024,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let branch = TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::branch(
                    GraphTest::common(this as *mut GraphTest),
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_false = TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let if_true = TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            rt::local!(matcher = BranchMatcher::construct(branch));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(BranchMatcher::matched(matcher)),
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
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                            2032,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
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
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"branch".as_ptr(),
                    c"matcher.Branch()".as_ptr(),
                    &raw const branch,
                    &BranchMatcher::branch(matcher),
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2033,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"if_true".as_ptr(),
                    c"matcher.IfTrue()".as_ptr(),
                    &raw const if_true,
                    &BranchMatcher::if_true(matcher),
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2034,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"if_false".as_ptr(),
                    c"matcher.IfFalse()".as_ptr(),
                    &raw const if_false,
                    &BranchMatcher::if_false(matcher),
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2035,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let branch = TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::branch(
                    GraphTest::common(this as *mut GraphTest),
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_false = TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let if_true = TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_value(GraphTest::common(this as *mut GraphTest), 33, 0, BranchHint::None),
                branch,
            );
            rt::local!(matcher = BranchMatcher::construct(branch));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(BranchMatcher::matched(matcher)),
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
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                            2044,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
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
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"branch".as_ptr(),
                    c"matcher.Branch()".as_ptr(),
                    &raw const branch,
                    &BranchMatcher::branch(matcher),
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2045,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"if_true".as_ptr(),
                    c"matcher.IfTrue()".as_ptr(),
                    &raw const if_true,
                    &BranchMatcher::if_true(matcher),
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2046,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"if_false".as_ptr(),
                    c"matcher.IfFalse()".as_ptr(),
                    &raw const if_false,
                    &BranchMatcher::if_false(matcher),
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2047,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static NODE_MATCHER_TEST_BRANCH_MATCHER_MATCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_matcher_test_branch_matcher_match_test_test_info() {
    *NODE_MATCHER_TEST_BRANCH_MATCHER_MATCH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"NodeMatcherTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchMatcher_match".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2013)).0, get_type_id_node_matcher_test(), SuiteApiResolver::<NodeMatcherTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(), 2013), SuiteApiResolver::<NodeMatcherTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(), 2013), UniquePtrNodeMatcherTestBranchMatcherMatchTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<NodeMatcherTestBranchMatcherMatchTest>, UniquePtrNodeMatcherTestBranchMatcherMatchTest>(TestFactoryImpl::<NodeMatcherTestBranchMatcherMatchTest>::new_node_matcher_test_branch_matcher_match_test())).0) as *mut TestFactoryBase)
    };
}

impl NodeMatcherTestBranchMatcherMatchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeMatcherTest::construct(this as *mut NodeMatcherTest);
        *(this as *mut *const rt::Table) = rt::table!(NODE_MATCHER_TEST_BRANCH_MATCHER_MATCH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeMatcherTest::destroy(this as *mut NodeMatcherTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTestBranchMatcherMatchTestVtable {
    pub destroy: unsafe fn(*mut NodeMatcherTestBranchMatcherMatchTest),
    pub delete: unsafe fn(*mut NodeMatcherTestBranchMatcherMatchTest),
    pub set_up: unsafe fn(*mut NodeMatcherTestBranchMatcherMatchTest),
    pub tear_down: unsafe fn(*mut NodeMatcherTestBranchMatcherMatchTest),
    pub test_body: unsafe fn(*mut NodeMatcherTestBranchMatcherMatchTest),
    pub setup: unsafe fn(*mut NodeMatcherTestBranchMatcherMatchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_MATCHER_TEST_BRANCH_MATCHER_MATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<NodeMatcherTestBranchMatcherMatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeMatcherTestBranchMatcherMatchTestVtable {
        destroy: NodeMatcherTestBranchMatcherMatchTest::destroy,
        delete: |p0| unsafe {
            NodeMatcherTestBranchMatcherMatchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodeMatcherTestBranchMatcherMatchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTestBranchMatcherFailTest {
    pub base: NodeMatcherTest,
}

impl NodeMatcherTestBranchMatcherFailTest {
    pub unsafe fn test_body(this: *mut Self) {
        let zero = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), 0),
        );
        {
            let branch = TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::branch(
                    GraphTest::common(this as *mut GraphTest),
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            rt::local!(matcher = BranchMatcher::construct(branch));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(BranchMatcher::matched(matcher)),
                        expected_result: false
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
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                            2060,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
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
        {
            let branch = TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::branch(
                    GraphTest::common(this as *mut GraphTest),
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            rt::local!(matcher = BranchMatcher::construct(branch));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(BranchMatcher::matched(matcher)),
                        expected_result: false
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
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                            2068,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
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
        {
            rt::local!(matcher = BranchMatcher::construct(zero));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(BranchMatcher::matched(matcher)),
                        expected_result: false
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
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                            2074,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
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
        let branch = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::branch(
                GraphTest::common(this as *mut GraphTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            zero,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let if_true = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let if_false = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    let mut t = rt::room!(BranchMatcher);
                    BranchMatcher::construct(&raw mut t, branch);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(BranchMatcher::matched(&raw mut t)),
                        expected_result: true,
                    }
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
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                        2081,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"BranchMatcher(branch).Matched()".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    let mut t = rt::room!(BranchMatcher);
                    BranchMatcher::construct(&raw mut t, if_true);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(BranchMatcher::matched(&raw mut t)),
                        expected_result: false,
                    }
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
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                        2082,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"BranchMatcher(if_true).Matched()".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    let mut t = rt::room!(BranchMatcher);
                    BranchMatcher::construct(&raw mut t, if_false);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(BranchMatcher::matched(&raw mut t)),
                        expected_result: false,
                    }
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
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                        2083,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"BranchMatcher(if_false).Matched()".as_ptr(),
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
        let sw = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::switch(GraphTest::common(this as *mut GraphTest), 5),
            zero,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let if_true = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
            sw,
        );
        let if_false = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
            sw,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    let mut t = rt::room!(BranchMatcher);
                    BranchMatcher::construct(&raw mut t, sw);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(BranchMatcher::matched(&raw mut t)),
                        expected_result: false,
                    }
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
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                        2090,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"BranchMatcher(sw).Matched()".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    let mut t = rt::room!(BranchMatcher);
                    BranchMatcher::construct(&raw mut t, if_true);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(BranchMatcher::matched(&raw mut t)),
                        expected_result: false,
                    }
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
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                        2091,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"BranchMatcher(if_true).Matched()".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    let mut t = rt::room!(BranchMatcher);
                    BranchMatcher::construct(&raw mut t, if_false);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(BranchMatcher::matched(&raw mut t)),
                        expected_result: false,
                    }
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
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                        2092,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"BranchMatcher(if_false).Matched()".as_ptr(),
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
        {
            let branch = TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::branch(
                    GraphTest::common(this as *mut GraphTest),
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_true = TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let if_value = TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_value(GraphTest::common(this as *mut GraphTest), 2, 0, BranchHint::None),
                branch,
            );
            rt::local!(matcher = BranchMatcher::construct(branch));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(BranchMatcher::matched(matcher)),
                        expected_result: false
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
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                            2100,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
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
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        let mut t = rt::room!(BranchMatcher);
                        BranchMatcher::construct(&raw mut t, if_true);
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(BranchMatcher::matched(&raw mut t)),
                            expected_result: false,
                        }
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
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                            2101,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"BranchMatcher(if_true).Matched()".as_ptr(),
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
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        let mut t = rt::room!(BranchMatcher);
                        BranchMatcher::construct(&raw mut t, if_value);
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(BranchMatcher::matched(&raw mut t)),
                            expected_result: false,
                        }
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
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                            2102,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"BranchMatcher(if_value).Matched()".as_ptr(),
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
}

pub static NODE_MATCHER_TEST_BRANCH_MATCHER_FAIL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_matcher_test_branch_matcher_fail_test_test_info() {
    *NODE_MATCHER_TEST_BRANCH_MATCHER_FAIL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"NodeMatcherTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BranchMatcher_fail".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2053)).0, get_type_id_node_matcher_test(), SuiteApiResolver::<NodeMatcherTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(), 2053), SuiteApiResolver::<NodeMatcherTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(), 2053), UniquePtrNodeMatcherTestBranchMatcherFailTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<NodeMatcherTestBranchMatcherFailTest>, UniquePtrNodeMatcherTestBranchMatcherFailTest>(TestFactoryImpl::<NodeMatcherTestBranchMatcherFailTest>::new_node_matcher_test_branch_matcher_fail_test())).0) as *mut TestFactoryBase)
    };
}

impl NodeMatcherTestBranchMatcherFailTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeMatcherTest::construct(this as *mut NodeMatcherTest);
        *(this as *mut *const rt::Table) = rt::table!(NODE_MATCHER_TEST_BRANCH_MATCHER_FAIL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeMatcherTest::destroy(this as *mut NodeMatcherTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTestBranchMatcherFailTestVtable {
    pub destroy: unsafe fn(*mut NodeMatcherTestBranchMatcherFailTest),
    pub delete: unsafe fn(*mut NodeMatcherTestBranchMatcherFailTest),
    pub set_up: unsafe fn(*mut NodeMatcherTestBranchMatcherFailTest),
    pub tear_down: unsafe fn(*mut NodeMatcherTestBranchMatcherFailTest),
    pub test_body: unsafe fn(*mut NodeMatcherTestBranchMatcherFailTest),
    pub setup: unsafe fn(*mut NodeMatcherTestBranchMatcherFailTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_MATCHER_TEST_BRANCH_MATCHER_FAIL_TEST_VTABLE: rt::Const<(
    rt::VTable<NodeMatcherTestBranchMatcherFailTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeMatcherTestBranchMatcherFailTestVtable {
        destroy: NodeMatcherTestBranchMatcherFailTest::destroy,
        delete: |p0| unsafe {
            NodeMatcherTestBranchMatcherFailTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodeMatcherTestBranchMatcherFailTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTestDiamondMatcherMatchTest {
    pub base: NodeMatcherTest,
}

impl NodeMatcherTestDiamondMatcherMatchTest {
    pub unsafe fn test_body(this: *mut Self) {
        let zero = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), 0),
        );
        {
            let branch = TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::branch(
                    GraphTest::common(this as *mut GraphTest),
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_true = TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let if_false = TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let merge = TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
                if_true,
                if_false,
            );
            rt::local!(matcher = DiamondMatcher::construct(merge));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(DiamondMatcher::matched(matcher)),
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
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                            2116,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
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
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"branch".as_ptr(),
                    c"matcher.Branch()".as_ptr(),
                    &raw const branch,
                    &DiamondMatcher::branch(matcher),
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2117,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"if_true".as_ptr(),
                    c"matcher.IfTrue()".as_ptr(),
                    &raw const if_true,
                    &DiamondMatcher::if_true(matcher),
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2118,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"if_false".as_ptr(),
                    c"matcher.IfFalse()".as_ptr(),
                    &raw const if_false,
                    &DiamondMatcher::if_false(matcher),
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2119,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"merge".as_ptr(),
                    c"matcher.Merge()".as_ptr(),
                    &raw const merge,
                    &DiamondMatcher::merge(matcher),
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2120,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let branch = TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::branch(
                    GraphTest::common(this as *mut GraphTest),
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_false = TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let if_true = TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let merge = TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
                if_true,
                if_false,
            );
            rt::local!(matcher = DiamondMatcher::construct(merge));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(DiamondMatcher::matched(matcher)),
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
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                            2129,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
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
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"branch".as_ptr(),
                    c"matcher.Branch()".as_ptr(),
                    &raw const branch,
                    &DiamondMatcher::branch(matcher),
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2130,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"if_true".as_ptr(),
                    c"matcher.IfTrue()".as_ptr(),
                    &raw const if_true,
                    &DiamondMatcher::if_true(matcher),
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2131,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"if_false".as_ptr(),
                    c"matcher.IfFalse()".as_ptr(),
                    &raw const if_false,
                    &DiamondMatcher::if_false(matcher),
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2132,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"merge".as_ptr(),
                    c"matcher.Merge()".as_ptr(),
                    &raw const merge,
                    &DiamondMatcher::merge(matcher),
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2133,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let branch = TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::branch(
                    GraphTest::common(this as *mut GraphTest),
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_true = TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let if_false = TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let merge = TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
                if_false,
                if_true,
            );
            rt::local!(matcher = DiamondMatcher::construct(merge));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(DiamondMatcher::matched(matcher)),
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
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                            2142,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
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
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"branch".as_ptr(),
                    c"matcher.Branch()".as_ptr(),
                    &raw const branch,
                    &DiamondMatcher::branch(matcher),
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2143,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"if_true".as_ptr(),
                    c"matcher.IfTrue()".as_ptr(),
                    &raw const if_true,
                    &DiamondMatcher::if_true(matcher),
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2144,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"if_false".as_ptr(),
                    c"matcher.IfFalse()".as_ptr(),
                    &raw const if_false,
                    &DiamondMatcher::if_false(matcher),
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2145,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"merge".as_ptr(),
                    c"matcher.Merge()".as_ptr(),
                    &raw const merge,
                    &DiamondMatcher::merge(matcher),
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2146,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static NODE_MATCHER_TEST_DIAMOND_MATCHER_MATCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_matcher_test_diamond_matcher_match_test_test_info() {
    *NODE_MATCHER_TEST_DIAMOND_MATCHER_MATCH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"NodeMatcherTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DiamondMatcher_match".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2107)).0, get_type_id_node_matcher_test(), SuiteApiResolver::<NodeMatcherTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(), 2107), SuiteApiResolver::<NodeMatcherTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(), 2107), UniquePtrNodeMatcherTestDiamondMatcherMatchTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<NodeMatcherTestDiamondMatcherMatchTest>, UniquePtrNodeMatcherTestDiamondMatcherMatchTest>(TestFactoryImpl::<NodeMatcherTestDiamondMatcherMatchTest>::new_node_matcher_test_diamond_matcher_match_test())).0) as *mut TestFactoryBase)
    };
}

impl NodeMatcherTestDiamondMatcherMatchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeMatcherTest::construct(this as *mut NodeMatcherTest);
        *(this as *mut *const rt::Table) = rt::table!(NODE_MATCHER_TEST_DIAMOND_MATCHER_MATCH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeMatcherTest::destroy(this as *mut NodeMatcherTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTestDiamondMatcherMatchTestVtable {
    pub destroy: unsafe fn(*mut NodeMatcherTestDiamondMatcherMatchTest),
    pub delete: unsafe fn(*mut NodeMatcherTestDiamondMatcherMatchTest),
    pub set_up: unsafe fn(*mut NodeMatcherTestDiamondMatcherMatchTest),
    pub tear_down: unsafe fn(*mut NodeMatcherTestDiamondMatcherMatchTest),
    pub test_body: unsafe fn(*mut NodeMatcherTestDiamondMatcherMatchTest),
    pub setup: unsafe fn(*mut NodeMatcherTestDiamondMatcherMatchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_MATCHER_TEST_DIAMOND_MATCHER_MATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<NodeMatcherTestDiamondMatcherMatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeMatcherTestDiamondMatcherMatchTestVtable {
        destroy: NodeMatcherTestDiamondMatcherMatchTest::destroy,
        delete: |p0| unsafe {
            NodeMatcherTestDiamondMatcherMatchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodeMatcherTestDiamondMatcherMatchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTestDiamondMatcherFailTest {
    pub base: NodeMatcherTest,
}

impl NodeMatcherTestDiamondMatcherFailTest {
    pub unsafe fn test_body(this: *mut Self) {
        let zero = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), 0),
        );
        {
            let branch = TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::branch(
                    GraphTest::common(this as *mut GraphTest),
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_true = TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let if_value = TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_value(GraphTest::common(this as *mut GraphTest), 1, 0, BranchHint::None),
                branch,
            );
            let merge = TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
                if_true,
                if_value,
            );
            rt::local!(matcher = DiamondMatcher::construct(merge));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(DiamondMatcher::matched(matcher)),
                        expected_result: false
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
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                            2160,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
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
        {
            let branch = TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::branch(
                    GraphTest::common(this as *mut GraphTest),
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_false = TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let if_value = TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_value(GraphTest::common(this as *mut GraphTest), 1, 0, BranchHint::None),
                branch,
            );
            let merge = TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
                if_false,
                if_value,
            );
            rt::local!(matcher = DiamondMatcher::construct(merge));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(DiamondMatcher::matched(matcher)),
                        expected_result: false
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
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                            2169,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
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
        {
            let branch = TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::branch(
                    GraphTest::common(this as *mut GraphTest),
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_true = TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let if_false = TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let merge = TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
                if_true,
                if_false,
            );
            rt::local!(matcher = DiamondMatcher::construct(merge));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(DiamondMatcher::matched(matcher)),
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
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                            2178,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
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
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"branch".as_ptr(),
                    c"matcher.Branch()".as_ptr(),
                    &raw const branch,
                    &DiamondMatcher::branch(matcher),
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2179,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"if_true".as_ptr(),
                    c"matcher.IfTrue()".as_ptr(),
                    &raw const if_true,
                    &DiamondMatcher::if_true(matcher),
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2180,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"if_false".as_ptr(),
                    c"matcher.IfFalse()".as_ptr(),
                    &raw const if_false,
                    &DiamondMatcher::if_false(matcher),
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2181,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"merge".as_ptr(),
                    c"matcher.Merge()".as_ptr(),
                    &raw const merge,
                    &DiamondMatcher::merge(matcher),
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
                            c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(),
                            2182,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        let mut t = rt::room!(DiamondMatcher);
                        DiamondMatcher::construct(&raw mut t, branch);
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(DiamondMatcher::matched(&raw mut t)),
                            expected_result: false,
                        }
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
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                            2184,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"DiamondMatcher(branch).Matched()".as_ptr(),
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
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        let mut t = rt::room!(DiamondMatcher);
                        DiamondMatcher::construct(&raw mut t, if_true);
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(DiamondMatcher::matched(&raw mut t)),
                            expected_result: false,
                        }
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
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                            2185,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"DiamondMatcher(if_true).Matched()".as_ptr(),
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
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        let mut t = rt::room!(DiamondMatcher);
                        DiamondMatcher::construct(&raw mut t, if_false);
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(DiamondMatcher::matched(&raw mut t)),
                            expected_result: false,
                        }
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
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                            2186,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"DiamondMatcher(if_false).Matched()".as_ptr(),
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
        {
            let branch = TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::branch(
                    GraphTest::common(this as *mut GraphTest),
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_true = TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let if_false = TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let merge = TFGraph::new_node_node_node_operator_3(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 3),
                if_true,
                if_false,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            rt::local!(matcher = DiamondMatcher::construct(merge));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(DiamondMatcher::matched(matcher)),
                        expected_result: false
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
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                            2196,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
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
        {
            let branch = TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::branch(
                    GraphTest::common(this as *mut GraphTest),
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_true = TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let if_false = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
            let merge = TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
                if_true,
                if_false,
            );
            rt::local!(matcher = DiamondMatcher::construct(merge));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(DiamondMatcher::matched(matcher)),
                        expected_result: false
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
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                            2205,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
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
        {
            let branch = TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::branch(
                    GraphTest::common(this as *mut GraphTest),
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_true = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
            let if_false = TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
                branch,
            );
            let merge = TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
                if_true,
                if_false,
            );
            rt::local!(matcher = DiamondMatcher::construct(merge));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(DiamondMatcher::matched(matcher)),
                        expected_result: false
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
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                            2214,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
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
        {
            let branch1 = TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::branch(
                    GraphTest::common(this as *mut GraphTest),
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let branch2 = TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::branch(
                    GraphTest::common(this as *mut GraphTest),
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                zero,
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let if_true = TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
                branch1,
            );
            let if_false = TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
                branch2,
            );
            let merge = TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
                if_true,
                if_false,
            );
            rt::local!(matcher = DiamondMatcher::construct(merge));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(DiamondMatcher::matched(matcher)),
                        expected_result: false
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
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc"),
                            2226,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"matcher.Matched()".as_ptr(),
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
}

pub static NODE_MATCHER_TEST_DIAMOND_MATCHER_FAIL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_matcher_test_diamond_matcher_fail_test_test_info() {
    *NODE_MATCHER_TEST_DIAMOND_MATCHER_FAIL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"NodeMatcherTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DiamondMatcher_fail".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 2151)).0, get_type_id_node_matcher_test(), SuiteApiResolver::<NodeMatcherTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(), 2151), SuiteApiResolver::<NodeMatcherTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-matchers-unittest.cc".as_ptr(), 2151), UniquePtrNodeMatcherTestDiamondMatcherFailTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<NodeMatcherTestDiamondMatcherFailTest>, UniquePtrNodeMatcherTestDiamondMatcherFailTest>(TestFactoryImpl::<NodeMatcherTestDiamondMatcherFailTest>::new_node_matcher_test_diamond_matcher_fail_test())).0) as *mut TestFactoryBase)
    };
}

impl NodeMatcherTestDiamondMatcherFailTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeMatcherTest::construct(this as *mut NodeMatcherTest);
        *(this as *mut *const rt::Table) = rt::table!(NODE_MATCHER_TEST_DIAMOND_MATCHER_FAIL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeMatcherTest::destroy(this as *mut NodeMatcherTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTestDiamondMatcherFailTestVtable {
    pub destroy: unsafe fn(*mut NodeMatcherTestDiamondMatcherFailTest),
    pub delete: unsafe fn(*mut NodeMatcherTestDiamondMatcherFailTest),
    pub set_up: unsafe fn(*mut NodeMatcherTestDiamondMatcherFailTest),
    pub tear_down: unsafe fn(*mut NodeMatcherTestDiamondMatcherFailTest),
    pub test_body: unsafe fn(*mut NodeMatcherTestDiamondMatcherFailTest),
    pub setup: unsafe fn(*mut NodeMatcherTestDiamondMatcherFailTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_MATCHER_TEST_DIAMOND_MATCHER_FAIL_TEST_VTABLE: rt::Const<(
    rt::VTable<NodeMatcherTestDiamondMatcherFailTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeMatcherTestDiamondMatcherFailTestVtable {
        destroy: NodeMatcherTestDiamondMatcherFailTest::destroy,
        delete: |p0| unsafe {
            NodeMatcherTestDiamondMatcherFailTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodeMatcherTestDiamondMatcherFailTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
