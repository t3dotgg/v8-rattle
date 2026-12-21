// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/node-matchers-unittest.cc

use std::ptr;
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
use crate::src::compiler::common_operator::BranchSemantics;
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder, StoreRepresentation};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{
    AddMatcher, BaseWithIndexAndDisplacement32Matcher, BaseWithIndexAndDisplacement64Matcher,
    BaseWithIndexAndDisplacementMatcher, BinopMatcher, BranchMatcher, DiamondMatcher, DisplacementMode, IntMatcher,
};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_node_matcher_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_eq_4, expect_eq_5,
    expect_false, expect_false_2, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTest {
    pub base: GraphTest,
    pub machine: MachineOperatorBuilder,
}

rt::derives!(NodeMatcherTest, base: GraphTest);

impl NodeMatcherTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_MATCHER_TEST_VTABLE));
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
    type_info: ptr::null(),
    slots: NodeMatcherTestVtable {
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

pub unsafe fn check_base_with_index_and_displacement<
    T: Copy,
    const N: u32,
    const M: u8,
    const K: u32,
    const L: u32,
    const N2: u32,
    const N2_2: u32,
>(
    matcher: Ptr<BaseWithIndexAndDisplacementMatcher<AddMatcher<BinopMatcher<IntMatcher<T, N>, M>, K, L, N2, N2_2>>>,
    index: Ptr<Node>,
    scale: i32,
    base: Ptr<Node>,
    displacement: Ptr<Node>,
    displacement_mode: DisplacementMode,
) {
    expect_true!(
        matcher.matches(),
        c"../../test/unittests/compiler/node-matchers-unittest.cc",
        c"matcher->matches()",
        35
    );
    expect_eq_4!(
        index.p(),
        Ptr::to(&mut matcher.index()),
        c"index",
        c"matcher->index()",
        c"../../test/unittests/compiler/node-matchers-unittest.cc",
        36
    );
    expect_eq!(
        scale.p(),
        Ptr::to(&mut matcher.scale()),
        i32,
        i32,
        c"scale",
        c"matcher->scale()",
        c"../../test/unittests/compiler/node-matchers-unittest.cc",
        37
    );
    expect_eq_4!(
        base.p(),
        Ptr::to(&mut matcher.base()),
        c"base",
        c"matcher->base()",
        c"../../test/unittests/compiler/node-matchers-unittest.cc",
        38
    );
    expect_eq_4!(
        displacement.p(),
        Ptr::to(&mut matcher.displacement()),
        c"displacement",
        c"matcher->displacement()",
        c"../../test/unittests/compiler/node-matchers-unittest.cc",
        39
    );
    expect_eq_2!(
        displacement_mode.p(),
        Ptr::to(&mut matcher.displacement_mode()),
        DisplacementMode,
        DisplacementMode,
        c"displacement_mode",
        c"matcher->displacement_mode()",
        c"../../test/unittests/compiler/node-matchers-unittest.cc",
        40
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcherTestScaledWithOffset32MatcherTest {
    pub base: NodeMatcherTest,
}

rt::derives!(NodeMatcherTestScaledWithOffset32MatcherTest, base: NodeMatcherTest);

impl NodeMatcherTestScaledWithOffset32MatcherTest {
    pub unsafe fn test_body(&self) {
        self.graph().set_start(self.graph().new_node_2(self.common().start(0)));
        let d0_op = self.common().int32_constant(0);
        let d0 = self.graph().new_node_2(d0_op);
        let d1_op = self.common().int32_constant(1);
        let d1 = self.graph().new_node_2(d1_op);
        let d2_op = self.common().int32_constant(2);
        let d2 = self.graph().new_node_2(d2_op);
        let d3_op = self.common().int32_constant(3);
        let d3 = self.graph().new_node_2(d3_op);
        let d4_op = self.common().int32_constant(4);
        let d4 = self.graph().new_node_2(d4_op);
        let d5_op = self.common().int32_constant(5);
        let d5 = self.graph().new_node_2(d5_op);
        let d7_op = self.common().int32_constant(7);
        let d7 = self.graph().new_node_2(d7_op);
        let d8_op = self.common().int32_constant(8);
        let d8 = self.graph().new_node_2(d8_op);
        let d9_op = self.common().int32_constant(9);
        let d9 = self.graph().new_node_2(d9_op);
        let d15_op = self.common().int32_constant(15);
        let d15 = self.graph().new_node_2(d15_op);
        let b0_op = self.common().parameter(0, Ptr::null());
        let b0 = self.graph().new_node_with_node(b0_op, self.graph().start());
        let b1_op = self.common().parameter(1, Ptr::null());
        let b1 = self.graph().new_node_with_node(b1_op, self.graph().start());
        let p1_op = self.common().parameter(3, Ptr::null());
        let p1 = self.graph().new_node_with_node(p1_op, self.graph().start());
        let a_op = self.machine().int32_add();
        let sub_op = self.machine().int32_sub();
        let m_op = self.machine().int32_mul();
        let mut m1 = self.graph().new_node_with_2_nodes(m_op, p1, d1);
        let mut m2 = self.graph().new_node_with_2_nodes(m_op, p1, d2);
        let m3 = self.graph().new_node_with_2_nodes(m_op, p1, d3);
        let mut m4 = self.graph().new_node_with_2_nodes(m_op, p1, d4);
        self.graph().new_node_with_2_nodes(m_op, p1, d5);
        self.graph().new_node_with_2_nodes(m_op, p1, d7);
        let mut m8 = self.graph().new_node_with_2_nodes(m_op, p1, d8);
        self.graph().new_node_with_2_nodes(m_op, p1, d9);
        let s_op = self.machine().word32_shl();
        let mut s0 = self.graph().new_node_with_2_nodes(s_op, p1, d0);
        let mut s1 = self.graph().new_node_with_2_nodes(s_op, p1, d1);
        let mut s2 = self.graph().new_node_with_2_nodes(s_op, p1, d2);
        let mut s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        let s4 = self.graph().new_node_with_2_nodes(s_op, p1, d4);
        let rep = StoreRepresentation::new(MachineRepresentation::Word32, WriteBarrierKind::NoWriteBarrier);
        // 1 INPUT

        // Only relevant test dases is Checking for non-match.
        let match0 = BaseWithIndexAndDisplacement32Matcher::new(d15);
        expect_false!(
            match0.matches(),
            c"../../test/unittests/compiler/node-matchers-unittest.cc",
            c"match0.matches()",
            146
        );
        // 2 INPUT

        // (B0 + B1) -> [B0, 0, B1, NULL]
        let mut match1 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, b1));
        check_base_with_index_and_displacement(
            match1.p(),
            b1,
            0,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + D15) -> [NULL, 0, B0, D15]
        let mut match2 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, d15));
        check_base_with_index_and_displacement(
            match2.p(),
            Ptr::null(),
            0,
            b0,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + B0) -> [NULL, 0, B0, D15]
        let mut match3 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, b0));
        check_base_with_index_and_displacement(
            match3.p(),
            Ptr::null(),
            0,
            b0,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + M1) -> [p1, 0, B0, NULL]
        let mut match4 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, m1));
        check_base_with_index_and_displacement(
            match4.p(),
            p1,
            0,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (M1 + B0) -> [p1, 0, B0, NULL]
        m1 = self.graph().new_node_with_2_nodes(m_op, p1, d1);
        let mut match5 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, m1, b0));
        check_base_with_index_and_displacement(
            match5.p(),
            p1,
            0,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + M1) -> [P1, 0, NULL, D15]
        m1 = self.graph().new_node_with_2_nodes(m_op, p1, d1);
        let mut match6 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, m1));
        check_base_with_index_and_displacement(
            match6.p(),
            p1,
            0,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (M1 + D15) -> [P1, 0, NULL, D15]
        m1 = self.graph().new_node_with_2_nodes(m_op, p1, d1);
        let mut match7 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, m1, d15));
        check_base_with_index_and_displacement(
            match7.p(),
            p1,
            0,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + S0) -> [p1, 0, B0, NULL]
        let mut match8 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, s0));
        check_base_with_index_and_displacement(
            match8.p(),
            p1,
            0,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S0 + B0) -> [p1, 0, B0, NULL]
        s0 = self.graph().new_node_with_2_nodes(s_op, p1, d0);
        let mut match9 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s0, b0));
        check_base_with_index_and_displacement(
            match9.p(),
            p1,
            0,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S0) -> [P1, 0, NULL, D15]
        s0 = self.graph().new_node_with_2_nodes(s_op, p1, d0);
        let mut match10 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, s0));
        check_base_with_index_and_displacement(
            match10.p(),
            p1,
            0,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (S0 + D15) -> [P1, 0, NULL, D15]
        s0 = self.graph().new_node_with_2_nodes(s_op, p1, d0);
        let mut match11 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s0, d15));
        check_base_with_index_and_displacement(
            match11.p(),
            p1,
            0,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + M2) -> [p1, 1, B0, NULL]
        let mut match12 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, m2));
        check_base_with_index_and_displacement(
            match12.p(),
            p1,
            1,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (M2 + B0) -> [p1, 1, B0, NULL]
        m2 = self.graph().new_node_with_2_nodes(m_op, p1, d2);
        let mut match13 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, m2, b0));
        check_base_with_index_and_displacement(
            match13.p(),
            p1,
            1,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + M2) -> [P1, 1, NULL, D15]
        m2 = self.graph().new_node_with_2_nodes(m_op, p1, d2);
        let mut match14 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, m2));
        check_base_with_index_and_displacement(
            match14.p(),
            p1,
            1,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (M2 + D15) -> [P1, 1, NULL, D15]
        m2 = self.graph().new_node_with_2_nodes(m_op, p1, d2);
        let mut match15 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, m2, d15));
        check_base_with_index_and_displacement(
            match15.p(),
            p1,
            1,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + S1) -> [p1, 1, B0, NULL]
        let mut match16 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, s1));
        check_base_with_index_and_displacement(
            match16.p(),
            p1,
            1,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S1 + B0) -> [p1, 1, B0, NULL]
        s1 = self.graph().new_node_with_2_nodes(s_op, p1, d1);
        let mut match17 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s1, b0));
        check_base_with_index_and_displacement(
            match17.p(),
            p1,
            1,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S1) -> [P1, 1, NULL, D15]
        s1 = self.graph().new_node_with_2_nodes(s_op, p1, d1);
        let mut match18 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, s1));
        check_base_with_index_and_displacement(
            match18.p(),
            p1,
            1,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (S1 + D15) -> [P1, 1, NULL, D15]
        s1 = self.graph().new_node_with_2_nodes(s_op, p1, d1);
        let mut match19 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s1, d15));
        check_base_with_index_and_displacement(
            match19.p(),
            p1,
            1,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + M4) -> [p1, 2, B0, NULL]
        let mut match20 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, m4));
        check_base_with_index_and_displacement(
            match20.p(),
            p1,
            2,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (M4 + B0) -> [p1, 2, B0, NULL]
        m4 = self.graph().new_node_with_2_nodes(m_op, p1, d4);
        let mut match21 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, m4, b0));
        check_base_with_index_and_displacement(
            match21.p(),
            p1,
            2,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + M4) -> [p1, 2, NULL, D15]
        m4 = self.graph().new_node_with_2_nodes(m_op, p1, d4);
        let mut match22 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, m4));
        check_base_with_index_and_displacement(
            match22.p(),
            p1,
            2,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (M4 + D15) -> [p1, 2, NULL, D15]
        m4 = self.graph().new_node_with_2_nodes(m_op, p1, d4);
        let mut match23 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, m4, d15));
        check_base_with_index_and_displacement(
            match23.p(),
            p1,
            2,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + S2) -> [p1, 2, B0, NULL]
        let mut match24 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, s2));
        check_base_with_index_and_displacement(
            match24.p(),
            p1,
            2,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S2 + B0) -> [p1, 2, B0, NULL]
        s2 = self.graph().new_node_with_2_nodes(s_op, p1, d2);
        let mut match25 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s2, b0));
        check_base_with_index_and_displacement(
            match25.p(),
            p1,
            2,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S2) -> [p1, 2, NULL, D15]
        s2 = self.graph().new_node_with_2_nodes(s_op, p1, d2);
        let mut match26 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, s2));
        check_base_with_index_and_displacement(
            match26.p(),
            p1,
            2,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (S2 + D15) -> [p1, 2, NULL, D15]
        s2 = self.graph().new_node_with_2_nodes(s_op, p1, d2);
        let mut match27 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s2, d15));
        check_base_with_index_and_displacement(
            match27.p(),
            p1,
            2,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + M8) -> [p1, 2, B0, NULL]
        let mut match28 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, m8));
        check_base_with_index_and_displacement(
            match28.p(),
            p1,
            3,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (M8 + B0) -> [p1, 2, B0, NULL]
        m8 = self.graph().new_node_with_2_nodes(m_op, p1, d8);
        let mut match29 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, m8, b0));
        check_base_with_index_and_displacement(
            match29.p(),
            p1,
            3,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + M8) -> [p1, 2, NULL, D15]
        m8 = self.graph().new_node_with_2_nodes(m_op, p1, d8);
        let mut match30 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, m8));
        check_base_with_index_and_displacement(
            match30.p(),
            p1,
            3,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (M8 + D15) -> [p1, 2, NULL, D15]
        m8 = self.graph().new_node_with_2_nodes(m_op, p1, d8);
        let mut match31 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, m8, d15));
        check_base_with_index_and_displacement(
            match31.p(),
            p1,
            3,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + S3) -> [p1, 2, B0, NULL]
        let mut match32 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, s3));
        check_base_with_index_and_displacement(
            match32.p(),
            p1,
            3,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S3 + B0) -> [p1, 2, B0, NULL]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        let mut match33 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s3, b0));
        check_base_with_index_and_displacement(
            match33.p(),
            p1,
            3,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S3) -> [p1, 2, NULL, D15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        let mut match34 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, s3));
        check_base_with_index_and_displacement(
            match34.p(),
            p1,
            3,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (S3 + D15) -> [p1, 2, NULL, D15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        let mut match35 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s3, d15));
        check_base_with_index_and_displacement(
            match35.p(),
            p1,
            3,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // 2 INPUT - NEGATIVE CASES

        // (M3 + B1) -> [B0, 0, M3, NULL]
        let mut match36 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b1, m3));
        check_base_with_index_and_displacement(
            match36.p(),
            m3,
            0,
            b1,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S4 + B1) -> [B0, 0, S4, NULL]
        let mut match37 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b1, s4));
        check_base_with_index_and_displacement(
            match37.p(),
            s4,
            0,
            b1,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // 3 INPUT

        // (D15 + S3) + B0 -> [p1, 2, b0, d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        let mut match38 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(
            a_op,
            self.graph().new_node_with_2_nodes(a_op, d15, s3),
            b0,
        ));
        check_base_with_index_and_displacement(match38.p(), p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // (B0 + D15) + S3 -> [p1, 2, b0, d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        let mut match39 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(
            a_op,
            self.graph().new_node_with_2_nodes(a_op, b0, d15),
            s3,
        ));
        check_base_with_index_and_displacement(match39.p(), p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // (S3 + B0) + D15 -> [p1, 2, b0, d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        let mut match40 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(
            a_op,
            self.graph().new_node_with_2_nodes(a_op, s3, b0),
            d15,
        ));
        check_base_with_index_and_displacement(match40.p(), p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // D15 + (S3 + B0) -> [p1, 2, b0, d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        let mut match41 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(
            a_op,
            d15,
            self.graph().new_node_with_2_nodes(a_op, s3, b0),
        ));
        check_base_with_index_and_displacement(match41.p(), p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // B0 + (D15 + S3) -> [p1, 2, b0, d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        let mut match42 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(
            a_op,
            b0,
            self.graph().new_node_with_2_nodes(a_op, d15, s3),
        ));
        check_base_with_index_and_displacement(match42.p(), p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // S3 + (B0 + D15) -> [p1, 2, b0, d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        let mut match43 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(
            a_op,
            s3,
            self.graph().new_node_with_2_nodes(a_op, b0, d15),
        ));
        check_base_with_index_and_displacement(match43.p(), p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // S3 + (B0 - D15) -> [p1, 2, b0, d15, true]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        let mut match44 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(
            a_op,
            s3,
            self.graph().new_node_with_2_nodes(sub_op, b0, d15),
        ));
        check_base_with_index_and_displacement(match44.p(), p1, 3, b0, d15, DisplacementMode::NegativeDisplacement);
        // B0 + (B1 - D15) -> [p1, 2, b0, d15, true]
        let mut match45 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(
            a_op,
            b0,
            self.graph().new_node_with_2_nodes(sub_op, b1, d15),
        ));
        check_base_with_index_and_displacement(match45.p(), b1, 0, b0, d15, DisplacementMode::NegativeDisplacement);
        // (B0 - D15) + S3 -> [p1, 2, b0, d15, true]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        let mut match46 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(
            a_op,
            self.graph().new_node_with_2_nodes(sub_op, b0, d15),
            s3,
        ));
        check_base_with_index_and_displacement(match46.p(), p1, 3, b0, d15, DisplacementMode::NegativeDisplacement);
        // 4 INPUT - with addressing operand uses

        // (B0 + M1) -> [p1, 0, B0, NULL]
        m1 = self.graph().new_node_with_2_nodes(m_op, p1, d1);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m1,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m1,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m1, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m1, d0);
        let mut match47 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, m1));
        check_base_with_index_and_displacement(
            match47.p(),
            p1,
            0,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (M1 + B0) -> [p1, 0, B0, NULL]
        m1 = self.graph().new_node_with_2_nodes(m_op, p1, d1);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m1,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m1,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m1, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m1, d0);
        let mut match48 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, m1, b0));
        check_base_with_index_and_displacement(
            match48.p(),
            p1,
            0,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + M1) -> [P1, 0, NULL, D15]
        m1 = self.graph().new_node_with_2_nodes(m_op, p1, d1);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m1,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m1,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m1, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m1, d0);
        let mut match49 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, m1));
        check_base_with_index_and_displacement(
            match49.p(),
            p1,
            0,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (M1 + D15) -> [P1, 0, NULL, D15]
        m1 = self.graph().new_node_with_2_nodes(m_op, p1, d1);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m1,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m1,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m1, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m1, d0);
        let mut match50 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, m1, d15));
        check_base_with_index_and_displacement(
            match50.p(),
            p1,
            0,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + S0) -> [p1, 0, B0, NULL]
        s0 = self.graph().new_node_with_2_nodes(s_op, p1, d0);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s0,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s0, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s0, d0);
        let mut match51 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, s0));
        check_base_with_index_and_displacement(
            match51.p(),
            p1,
            0,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S0 + B0) -> [p1, 0, B0, NULL]
        s0 = self.graph().new_node_with_2_nodes(s_op, p1, d0);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s0,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s0, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s0, d0);
        let mut match52 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s0, b0));
        check_base_with_index_and_displacement(
            match52.p(),
            p1,
            0,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S0) -> [P1, 0, NULL, D15]
        s0 = self.graph().new_node_with_2_nodes(s_op, p1, d0);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s0,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s0, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s0, d0);
        let mut match53 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, s0));
        check_base_with_index_and_displacement(
            match53.p(),
            p1,
            0,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (S0 + D15) -> [P1, 0, NULL, D15]
        s0 = self.graph().new_node_with_2_nodes(s_op, p1, d0);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s0,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s0, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s0, d0);
        let mut match54 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s0, d15));
        check_base_with_index_and_displacement(
            match54.p(),
            p1,
            0,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + M2) -> [p1, 1, B0, NULL]
        m2 = self.graph().new_node_with_2_nodes(m_op, p1, d2);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m2,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m2,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m2, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m2, d0);
        let mut match55 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, m2));
        check_base_with_index_and_displacement(
            match55.p(),
            p1,
            1,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (M2 + B0) -> [p1, 1, B0, NULL]
        m2 = self.graph().new_node_with_2_nodes(m_op, p1, d2);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m2,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m2,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m2, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m2, d0);
        let mut match56 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, m2, b0));
        check_base_with_index_and_displacement(
            match56.p(),
            p1,
            1,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + M2) -> [P1, 1, NULL, D15]
        m2 = self.graph().new_node_with_2_nodes(m_op, p1, d2);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m2,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m2,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m2, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m2, d0);
        let mut match57 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, m2));
        check_base_with_index_and_displacement(
            match57.p(),
            p1,
            1,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (M2 + D15) -> [P1, 1, NULL, D15]
        m2 = self.graph().new_node_with_2_nodes(m_op, p1, d2);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m2,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m2,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m2, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m2, d0);
        let mut match58 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, m2, d15));
        check_base_with_index_and_displacement(
            match58.p(),
            p1,
            1,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + S1) -> [p1, 1, B0, NULL]
        s1 = self.graph().new_node_with_2_nodes(s_op, p1, d1);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s1,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s1,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s1, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s1, d0);
        let mut match59 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, s1));
        check_base_with_index_and_displacement(
            match59.p(),
            p1,
            1,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S1 + B0) -> [p1, 1, B0, NULL]
        s1 = self.graph().new_node_with_2_nodes(s_op, p1, d1);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s1,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s1,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s1, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s1, d0);
        let mut match60 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s1, b0));
        check_base_with_index_and_displacement(
            match60.p(),
            p1,
            1,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S1) -> [P1, 1, NULL, D15]
        s1 = self.graph().new_node_with_2_nodes(s_op, p1, d1);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s1,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s1,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s1, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s1, d0);
        let mut match61 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, s1));
        check_base_with_index_and_displacement(
            match61.p(),
            p1,
            1,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (S1 + D15) -> [P1, 1, NULL, D15]
        s1 = self.graph().new_node_with_2_nodes(s_op, p1, d1);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s1,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s1,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s1, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s1, d0);
        let mut match62 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s1, d15));
        check_base_with_index_and_displacement(
            match62.p(),
            p1,
            1,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + M4) -> [p1, 2, B0, NULL]
        m4 = self.graph().new_node_with_2_nodes(m_op, p1, d4);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m4,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m4,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m4, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m4, d0);
        let mut match63 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, m4));
        check_base_with_index_and_displacement(
            match63.p(),
            p1,
            2,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (M4 + B0) -> [p1, 2, B0, NULL]
        m4 = self.graph().new_node_with_2_nodes(m_op, p1, d4);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m4,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m4,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m4, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m4, d0);
        let mut match64 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, m4, b0));
        check_base_with_index_and_displacement(
            match64.p(),
            p1,
            2,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + M4) -> [p1, 2, NULL, D15]
        m4 = self.graph().new_node_with_2_nodes(m_op, p1, d4);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m4,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m4,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m4, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m4, d0);
        let mut match65 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, m4));
        check_base_with_index_and_displacement(
            match65.p(),
            p1,
            2,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (M4 + D15) -> [p1, 2, NULL, D15]
        m4 = self.graph().new_node_with_2_nodes(m_op, p1, d4);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m4,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m4,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m4, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m4, d0);
        let mut match66 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, m4, d15));
        check_base_with_index_and_displacement(
            match66.p(),
            p1,
            2,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + S2) -> [p1, 2, B0, NULL]
        s2 = self.graph().new_node_with_2_nodes(s_op, p1, d2);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s2,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s2,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s2, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s2, d0);
        let mut match67 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, s2));
        check_base_with_index_and_displacement(
            match67.p(),
            p1,
            2,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S2 + B0) -> [p1, 2, B0, NULL]
        s2 = self.graph().new_node_with_2_nodes(s_op, p1, d2);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s2,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s2,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s2, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s2, d0);
        let mut match68 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s2, b0));
        check_base_with_index_and_displacement(
            match68.p(),
            p1,
            2,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S2) -> [p1, 2, NULL, D15]
        s2 = self.graph().new_node_with_2_nodes(s_op, p1, d2);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s2,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s2,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s2, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s2, d0);
        let mut match69 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, s2));
        check_base_with_index_and_displacement(
            match69.p(),
            p1,
            2,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (S2 + D15) -> [p1, 2, NULL, D15]
        s2 = self.graph().new_node_with_2_nodes(s_op, p1, d2);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s2,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s2,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s2, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s2, d0);
        let mut match70 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s2, d15));
        check_base_with_index_and_displacement(
            match70.p(),
            p1,
            2,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + M8) -> [p1, 2, B0, NULL]
        m8 = self.graph().new_node_with_2_nodes(m_op, p1, d8);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m8,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m8,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m8, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m8, d0);
        let mut match71 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, m8));
        check_base_with_index_and_displacement(
            match71.p(),
            p1,
            3,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (M8 + B0) -> [p1, 2, B0, NULL]
        m8 = self.graph().new_node_with_2_nodes(m_op, p1, d8);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m8,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m8,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m8, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m8, d0);
        let mut match72 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, m8, b0));
        check_base_with_index_and_displacement(
            match72.p(),
            p1,
            3,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + M8) -> [p1, 2, NULL, D15]
        m8 = self.graph().new_node_with_2_nodes(m_op, p1, d8);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m8,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m8,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m8, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m8, d0);
        let mut match73 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, m8));
        check_base_with_index_and_displacement(
            match73.p(),
            p1,
            3,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (M8 + D15) -> [p1, 2, NULL, D15]
        m8 = self.graph().new_node_with_2_nodes(m_op, p1, d8);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m8,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m8,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m8, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m8, d0);
        let mut match74 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, m8, d15));
        check_base_with_index_and_displacement(
            match74.p(),
            p1,
            3,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + S3) -> [p1, 2, B0, NULL]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s3,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s3,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s3, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s3, d0);
        let mut match75 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, s3));
        check_base_with_index_and_displacement(
            match75.p(),
            p1,
            3,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S3 + B0) -> [p1, 2, B0, NULL]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s3,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s3,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s3, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s3, d0);
        let mut match76 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s3, b0));
        check_base_with_index_and_displacement(
            match76.p(),
            p1,
            3,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S3) -> [p1, 2, NULL, D15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s3,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s3,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s3, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s3, d0);
        let mut match77 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, s3));
        check_base_with_index_and_displacement(
            match77.p(),
            p1,
            3,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (S3 + D15) -> [p1, 2, NULL, D15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s3,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s3,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s3, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s3, d0);
        let mut match78 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s3, d15));
        check_base_with_index_and_displacement(
            match78.p(),
            p1,
            3,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S3) + B0 -> [p1, 2, b0, d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        let mut temp = self.graph().new_node_with_2_nodes(a_op, d15, s3);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            temp,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            temp,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), temp, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), temp, d0);
        let mut match79 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, temp, b0));
        check_base_with_index_and_displacement(match79.p(), p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // (B0 + D15) + S3 -> [p1, 2, b0, d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(a_op, b0, d15);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            temp,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            temp,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), temp, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), temp, d0);
        let mut match80 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, temp, s3));
        check_base_with_index_and_displacement(match80.p(), p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // (S3 + B0) + D15 -> [NULL, 0, (s3 + b0), d15]
        // Avoid changing simple addressing to complex addressing
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(a_op, s3, b0);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            temp,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            temp,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), temp, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), temp, d0);
        let mut match81 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, temp, d15));
        check_base_with_index_and_displacement(
            match81.p(),
            Ptr::null(),
            0,
            temp,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // D15 + (S3 + B0) -> [NULL, 0, (s3 + b0), d15]
        // Avoid changing simple addressing to complex addressing
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(a_op, s3, b0);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            temp,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            temp,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), temp, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), temp, d0);
        let mut match82 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, temp));
        check_base_with_index_and_displacement(
            match82.p(),
            Ptr::null(),
            0,
            temp,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // B0 + (D15 + S3) -> [p1, 2, b0, d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(a_op, d15, s3);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            temp,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            temp,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), temp, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), temp, d0);
        let mut match83 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, temp));
        check_base_with_index_and_displacement(match83.p(), p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // S3 + (B0 + D15) -> [p1, 2, b0, d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(a_op, b0, d15);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            temp,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            temp,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), temp, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), temp, d0);
        let mut match84 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s3, temp));
        check_base_with_index_and_displacement(match84.p(), p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // S3 + (B0 - D15) -> [p1, 2, b0, d15, true]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(sub_op, b0, d15);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            temp,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            temp,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), temp, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), temp, d0);
        let mut match85 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s3, temp));
        check_base_with_index_and_displacement(match85.p(), p1, 3, b0, d15, DisplacementMode::NegativeDisplacement);
        // B0 + (B1 - D15) -> [p1, 2, b0, d15, true]
        temp = self.graph().new_node_with_2_nodes(sub_op, b1, d15);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            temp,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            temp,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), temp, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), temp, d0);
        let mut match86 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, temp));
        check_base_with_index_and_displacement(match86.p(), b1, 0, b0, d15, DisplacementMode::NegativeDisplacement);
        // (B0 - D15) + S3 -> [p1, 2, b0, d15, true]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(sub_op, b0, d15);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            temp,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            temp,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), temp, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), temp, d0);
        let mut match87 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, temp, s3));
        check_base_with_index_and_displacement(match87.p(), p1, 3, b0, d15, DisplacementMode::NegativeDisplacement);
        // (B0 + B1) + D15 -> [NULL, 0, (b0 + b1), d15]
        // Avoid changing simple addressing to complex addressing
        temp = self.graph().new_node_with_2_nodes(a_op, b0, b1);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            temp,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            temp,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), temp, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), temp, d0);
        let mut match88 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, temp, d15));
        check_base_with_index_and_displacement(
            match88.p(),
            Ptr::null(),
            0,
            temp,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // D15 + (B0 + B1) -> [NULL, 0, (b0 + b1), d15]
        // Avoid changing simple addressing to complex addressing
        temp = self.graph().new_node_with_2_nodes(a_op, b0, b1);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            temp,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            temp,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), temp, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), temp, d0);
        let mut match89 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, temp));
        check_base_with_index_and_displacement(
            match89.p(),
            Ptr::null(),
            0,
            temp,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // 5 INPUT - with none-addressing operand uses

        // (B0 + M1) -> [b0, 0, m1, NULL]
        m1 = self.graph().new_node_with_2_nodes(m_op, p1, d1);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m1,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match90 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, m1));
        check_base_with_index_and_displacement(
            match90.p(),
            b0,
            0,
            m1,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (M1 + B0) -> [b0, 0, m1, NULL]
        m1 = self.graph().new_node_with_2_nodes(m_op, p1, d1);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m1,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match91 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, m1, b0));
        check_base_with_index_and_displacement(
            match91.p(),
            b0,
            0,
            m1,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + M1) -> [NULL, 0, m1, d15]
        m1 = self.graph().new_node_with_2_nodes(m_op, p1, d1);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m1,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match92 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, m1));
        check_base_with_index_and_displacement(
            match92.p(),
            Ptr::null(),
            0,
            m1,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (M1 + D15) -> [NULL, 0, m1, d15]
        m1 = self.graph().new_node_with_2_nodes(m_op, p1, d1);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m1,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match93 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, m1, d15));
        check_base_with_index_and_displacement(
            match93.p(),
            Ptr::null(),
            0,
            m1,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + S0) -> [b0, 0, s0, NULL]
        s0 = self.graph().new_node_with_2_nodes(s_op, p1, d0);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s0,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match94 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, s0));
        check_base_with_index_and_displacement(
            match94.p(),
            b0,
            0,
            s0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S0 + B0) -> [b0, 0, s0, NULL]
        s0 = self.graph().new_node_with_2_nodes(s_op, p1, d0);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s0,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match95 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s0, b0));
        check_base_with_index_and_displacement(
            match95.p(),
            b0,
            0,
            s0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S0) -> [NULL, 0, s0, d15]
        s0 = self.graph().new_node_with_2_nodes(s_op, p1, d0);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s0,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match96 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, s0));
        check_base_with_index_and_displacement(
            match96.p(),
            Ptr::null(),
            0,
            s0,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (S0 + D15) -> [NULL, 0, s0, d15]
        s0 = self.graph().new_node_with_2_nodes(s_op, p1, d0);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s0,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match97 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s0, d15));
        check_base_with_index_and_displacement(
            match97.p(),
            Ptr::null(),
            0,
            s0,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + M2) -> [b0, 0, m2, NULL]
        m2 = self.graph().new_node_with_2_nodes(m_op, p1, d2);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m2,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match98 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, m2));
        check_base_with_index_and_displacement(
            match98.p(),
            b0,
            0,
            m2,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (M2 + B0) -> [b0, 0, m2, NULL]
        m2 = self.graph().new_node_with_2_nodes(m_op, p1, d2);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m2,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match99 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, m2, b0));
        check_base_with_index_and_displacement(
            match99.p(),
            b0,
            0,
            m2,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + M2) -> [NULL, 0, m2, d15]
        m2 = self.graph().new_node_with_2_nodes(m_op, p1, d2);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m2,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match100 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, m2));
        check_base_with_index_and_displacement(
            match100.p(),
            Ptr::null(),
            0,
            m2,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (M2 + D15) -> [NULL, 0, m2, d15]
        m2 = self.graph().new_node_with_2_nodes(m_op, p1, d2);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m2,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match101 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, m2, d15));
        check_base_with_index_and_displacement(
            match101.p(),
            Ptr::null(),
            0,
            m2,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + S1) -> [b0, 0, s1, NULL]
        s1 = self.graph().new_node_with_2_nodes(s_op, p1, d1);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s1,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match102 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, s1));
        check_base_with_index_and_displacement(
            match102.p(),
            b0,
            0,
            s1,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S1 + B0) -> [b0, 0, s1, NULL]
        s1 = self.graph().new_node_with_2_nodes(s_op, p1, d1);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s1,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match103 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s1, b0));
        check_base_with_index_and_displacement(
            match103.p(),
            b0,
            0,
            s1,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S1) -> [NULL, 0, s1, d15]
        s1 = self.graph().new_node_with_2_nodes(s_op, p1, d1);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s1,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match104 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, s1));
        check_base_with_index_and_displacement(
            match104.p(),
            Ptr::null(),
            0,
            s1,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (S1 + D15) -> [NULL, 0, s1, d15]
        s1 = self.graph().new_node_with_2_nodes(s_op, p1, d1);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s1,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match105 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s1, d15));
        check_base_with_index_and_displacement(
            match105.p(),
            Ptr::null(),
            0,
            s1,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + M4) -> [b0, 0, m4, NULL]
        m4 = self.graph().new_node_with_2_nodes(m_op, p1, d4);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m4,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match106 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, m4));
        check_base_with_index_and_displacement(
            match106.p(),
            b0,
            0,
            m4,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (M4 + B0) -> [b0, 0, m4, NULL]
        m4 = self.graph().new_node_with_2_nodes(m_op, p1, d4);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m4,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match107 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, m4, b0));
        check_base_with_index_and_displacement(
            match107.p(),
            b0,
            0,
            m4,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + M4) -> [NULL, 0, m4, d15]
        m4 = self.graph().new_node_with_2_nodes(m_op, p1, d4);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m4,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match108 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, m4));
        check_base_with_index_and_displacement(
            match108.p(),
            Ptr::null(),
            0,
            m4,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (M4 + D15) -> [NULL, 0, m4, d15]
        m4 = self.graph().new_node_with_2_nodes(m_op, p1, d4);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m4,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match109 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, m4, d15));
        check_base_with_index_and_displacement(
            match109.p(),
            Ptr::null(),
            0,
            m4,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + S2) -> [b0, 0, s2, NULL]
        s2 = self.graph().new_node_with_2_nodes(s_op, p1, d2);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s2,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match110 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, s2));
        check_base_with_index_and_displacement(
            match110.p(),
            b0,
            0,
            s2,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S2 + B0) -> [b0, 0, s2, NULL]
        s2 = self.graph().new_node_with_2_nodes(s_op, p1, d2);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s2,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match111 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s2, b0));
        check_base_with_index_and_displacement(
            match111.p(),
            b0,
            0,
            s2,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S2) -> [NULL, 0, s2, d15]
        s2 = self.graph().new_node_with_2_nodes(s_op, p1, d2);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s2,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match112 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, s2));
        check_base_with_index_and_displacement(
            match112.p(),
            Ptr::null(),
            0,
            s2,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (S2 + D15) -> [NULL, 0, s2, d15]
        s2 = self.graph().new_node_with_2_nodes(s_op, p1, d2);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s2,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match113 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s2, d15));
        check_base_with_index_and_displacement(
            match113.p(),
            Ptr::null(),
            0,
            s2,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + M8) -> [b0, 0, m8, NULL]
        m8 = self.graph().new_node_with_2_nodes(m_op, p1, d8);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m8,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match114 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, m8));
        check_base_with_index_and_displacement(
            match114.p(),
            b0,
            0,
            m8,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (M8 + B0) -> [b0, 0, m8, NULL]
        m8 = self.graph().new_node_with_2_nodes(m_op, p1, d8);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m8,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match115 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, m8, b0));
        check_base_with_index_and_displacement(
            match115.p(),
            b0,
            0,
            m8,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + M8) -> [NULL, 0, m8, d15]
        m8 = self.graph().new_node_with_2_nodes(m_op, p1, d8);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m8,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match116 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, m8));
        check_base_with_index_and_displacement(
            match116.p(),
            Ptr::null(),
            0,
            m8,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (M8 + D15) -> [NULL, 0, m8, d15]
        m8 = self.graph().new_node_with_2_nodes(m_op, p1, d8);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m8,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match117 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, m8, d15));
        check_base_with_index_and_displacement(
            match117.p(),
            Ptr::null(),
            0,
            m8,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + S3) -> [b0, 0, s3, NULL]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s3,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match118 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, s3));
        check_base_with_index_and_displacement(
            match118.p(),
            b0,
            0,
            s3,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S3 + B0) -> [b0, 0, s3, NULL]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s3,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match119 = BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s3, b0));
        check_base_with_index_and_displacement(
            match119.p(),
            b0,
            0,
            s3,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S3) -> [NULL, 0, s3, d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s3,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match120 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, s3));
        check_base_with_index_and_displacement(
            match120.p(),
            Ptr::null(),
            0,
            s3,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (S3 + D15) -> [NULL, 0, s3, d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s3,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match121 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s3, d15));
        check_base_with_index_and_displacement(
            match121.p(),
            Ptr::null(),
            0,
            s3,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S3) + B0 -> [b0, 0, (D15 + S3), NULL]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(a_op, d15, s3);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            temp,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match122 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, temp, b0));
        check_base_with_index_and_displacement(
            match122.p(),
            b0,
            0,
            temp,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + D15) + S3 -> [p1, 3, (B0 + D15), NULL]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(a_op, b0, d15);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            temp,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match123 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, temp, s3));
        check_base_with_index_and_displacement(
            match123.p(),
            p1,
            3,
            temp,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S3 + B0) + D15 -> [NULL, 0, (S3 + B0), d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(a_op, s3, b0);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            temp,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match124 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, temp, d15));
        check_base_with_index_and_displacement(
            match124.p(),
            Ptr::null(),
            0,
            temp,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // D15 + (S3 + B0) -> [NULL, 0, (S3 + B0), d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(a_op, s3, b0);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            temp,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match125 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, temp));
        check_base_with_index_and_displacement(
            match125.p(),
            Ptr::null(),
            0,
            temp,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // B0 + (D15 + S3) -> [b0, 0, (D15 + S3), NULL]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(a_op, d15, s3);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            temp,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match126 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, temp));
        check_base_with_index_and_displacement(
            match126.p(),
            b0,
            0,
            temp,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // S3 + (B0 + D15) -> [p1, 3, (B0 + D15), NULL]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(a_op, b0, d15);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            temp,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match127 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s3, temp));
        check_base_with_index_and_displacement(
            match127.p(),
            p1,
            3,
            temp,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // S3 + (B0 - D15) -> [p1, 3, (B0 - D15), NULL]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(sub_op, b0, d15);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            temp,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match128 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, s3, temp));
        check_base_with_index_and_displacement(
            match128.p(),
            p1,
            3,
            temp,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // B0 + (B1 - D15) -> [b0, 0, (B1 - D15), NULL]
        temp = self.graph().new_node_with_2_nodes(sub_op, b1, d15);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            temp,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match129 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, temp));
        check_base_with_index_and_displacement(
            match129.p(),
            b0,
            0,
            temp,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 - D15) + S3 -> [p1, 3, temp, NULL]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(sub_op, b0, d15);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            temp,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match130 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, temp, s3));
        check_base_with_index_and_displacement(
            match130.p(),
            p1,
            3,
            temp,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + B1) + D15 -> [NULL, 0, (B0 + B1), d15]
        temp = self.graph().new_node_with_2_nodes(a_op, b0, b1);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            temp,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match131 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, temp, d15));
        check_base_with_index_and_displacement(
            match131.p(),
            Ptr::null(),
            0,
            temp,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // D15 + (B0 + B1) -> [NULL, 0, (B0 + B1), d15]
        temp = self.graph().new_node_with_2_nodes(a_op, b0, b1);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            temp,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match132 =
            BaseWithIndexAndDisplacement32Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, temp));
        check_base_with_index_and_displacement(
            match132.p(),
            Ptr::null(),
            0,
            temp,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NodeMatcherTest".p(), rt::zeroed!(allocator<i8>))).0), c"ScaledWithOffset32Matcher".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/node-matchers-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 57)).0), get_type_id_node_matcher_test(), SuiteApiResolver::<NodeMatcherTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-matchers-unittest.cc".p(), 57), SuiteApiResolver::<NodeMatcherTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-matchers-unittest.cc".p(), 57), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNodeMatcherTestScaledWithOffset32MatcherTest>(TestFactoryImpl::<NodeMatcherTestScaledWithOffset32MatcherTest>::new_node_matcher_test_scaled_with_offset32_matcher_test())).0).release().cast())
    };
}

impl NodeMatcherTestScaledWithOffset32MatcherTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeMatcherTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(NODE_MATCHER_TEST_SCALED_WITH_OFFSET32_MATCHER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeMatcherTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodeMatcherTestScaledWithOffset32MatcherTestVtable {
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
pub struct NodeMatcherTestScaledWithOffset64MatcherTest {
    pub base: NodeMatcherTest,
}

rt::derives!(NodeMatcherTestScaledWithOffset64MatcherTest, base: NodeMatcherTest);

impl NodeMatcherTestScaledWithOffset64MatcherTest {
    pub unsafe fn test_body(&self) {
        self.graph().set_start(self.graph().new_node_2(self.common().start(0)));
        let d0_op = self.common().int64_constant(0);
        let d0 = self.graph().new_node_2(d0_op);
        let d1_op = self.common().int64_constant(1);
        let d1 = self.graph().new_node_2(d1_op);
        let d2_op = self.common().int64_constant(2);
        let d2 = self.graph().new_node_2(d2_op);
        let d3_op = self.common().int64_constant(3);
        let d3 = self.graph().new_node_2(d3_op);
        let d4_op = self.common().int64_constant(4);
        let d4 = self.graph().new_node_2(d4_op);
        let d5_op = self.common().int64_constant(5);
        let d5 = self.graph().new_node_2(d5_op);
        let d7_op = self.common().int64_constant(7);
        let d7 = self.graph().new_node_2(d7_op);
        let d8_op = self.common().int64_constant(8);
        let d8 = self.graph().new_node_2(d8_op);
        let d9_op = self.common().int64_constant(9);
        let d9 = self.graph().new_node_2(d9_op);
        let d15_op = self.common().int64_constant(15);
        let d15 = self.graph().new_node_2(d15_op);
        let d15_32_op = self.common().int32_constant(15);
        let d15_32 = self.graph().new_node_2(d15_32_op);
        let b0_op = self.common().parameter(0, Ptr::null());
        let b0 = self.graph().new_node_with_node(b0_op, self.graph().start());
        let b1_op = self.common().parameter(1, Ptr::null());
        let b1 = self.graph().new_node_with_node(b1_op, self.graph().start());
        let p1_op = self.common().parameter(3, Ptr::null());
        let p1 = self.graph().new_node_with_node(p1_op, self.graph().start());
        let a_op = self.machine().int64_add();
        let sub_op = self.machine().int64_sub();
        let m_op = self.machine().int64_mul();
        let mut m1 = self.graph().new_node_with_2_nodes(m_op, p1, d1);
        let mut m2 = self.graph().new_node_with_2_nodes(m_op, p1, d2);
        let mut m3 = self.graph().new_node_with_2_nodes(m_op, p1, d3);
        let mut m4 = self.graph().new_node_with_2_nodes(m_op, p1, d4);
        let mut m5 = self.graph().new_node_with_2_nodes(m_op, p1, d5);
        self.graph().new_node_with_2_nodes(m_op, p1, d7);
        let mut m8 = self.graph().new_node_with_2_nodes(m_op, p1, d8);
        let mut m9 = self.graph().new_node_with_2_nodes(m_op, p1, d9);
        let s_op = self.machine().word64_shl();
        let mut s0 = self.graph().new_node_with_2_nodes(s_op, p1, d0);
        let mut s1 = self.graph().new_node_with_2_nodes(s_op, p1, d1);
        let mut s2 = self.graph().new_node_with_2_nodes(s_op, p1, d2);
        let mut s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        let s4 = self.graph().new_node_with_2_nodes(s_op, p1, d4);
        let rep = StoreRepresentation::new(MachineRepresentation::Word32, WriteBarrierKind::NoWriteBarrier);
        // 1 INPUT

        // Only relevant test dases is Checking for non-match.
        let match0 = BaseWithIndexAndDisplacement64Matcher::new(d15);
        expect_false!(
            match0.matches(),
            c"../../test/unittests/compiler/node-matchers-unittest.cc",
            c"match0.matches()",
            1097
        );
        // 2 INPUT

        // (B0 + B1) -> [B0, 0, B1, NULL]
        let mut match1 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, b1));
        check_base_with_index_and_displacement(
            match1.p(),
            b1,
            0,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + D15) -> [NULL, 0, B0, D15]
        let mut match2 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, d15));
        check_base_with_index_and_displacement(
            match2.p(),
            Ptr::null(),
            0,
            b0,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        let mut match2_32 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, d15_32));
        check_base_with_index_and_displacement(
            match2_32.p(),
            Ptr::null(),
            0,
            b0,
            d15_32,
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + B0) -> [NULL, 0, B0, D15]
        let mut match3 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, b0));
        check_base_with_index_and_displacement(
            match3.p(),
            Ptr::null(),
            0,
            b0,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + M1) -> [p1, 0, B0, NULL]
        let mut match4 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, m1));
        check_base_with_index_and_displacement(
            match4.p(),
            p1,
            0,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (M1 + B0) -> [p1, 0, B0, NULL]
        m1 = self.graph().new_node_with_2_nodes(m_op, p1, d1);
        let mut match5 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m1, b0));
        check_base_with_index_and_displacement(
            match5.p(),
            p1,
            0,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + M1) -> [P1, 0, NULL, D15]
        m1 = self.graph().new_node_with_2_nodes(m_op, p1, d1);
        let mut match6 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, m1));
        check_base_with_index_and_displacement(
            match6.p(),
            p1,
            0,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (M1 + D15) -> [P1, 0, NULL, D15]
        m1 = self.graph().new_node_with_2_nodes(m_op, p1, d1);
        let mut match7 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m1, d15));
        check_base_with_index_and_displacement(
            match7.p(),
            p1,
            0,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + S0) -> [p1, 0, B0, NULL]
        let mut match8 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, s0));
        check_base_with_index_and_displacement(
            match8.p(),
            p1,
            0,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S0 + B0) -> [p1, 0, B0, NULL]
        s0 = self.graph().new_node_with_2_nodes(s_op, p1, d0);
        let mut match9 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s0, b0));
        check_base_with_index_and_displacement(
            match9.p(),
            p1,
            0,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S0) -> [P1, 0, NULL, D15]
        s0 = self.graph().new_node_with_2_nodes(s_op, p1, d0);
        let mut match10 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, s0));
        check_base_with_index_and_displacement(
            match10.p(),
            p1,
            0,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (S0 + D15) -> [P1, 0, NULL, D15]
        s0 = self.graph().new_node_with_2_nodes(s_op, p1, d0);
        let mut match11 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s0, d15));
        check_base_with_index_and_displacement(
            match11.p(),
            p1,
            0,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + M2) -> [p1, 1, B0, NULL]
        let mut match12 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, m2));
        check_base_with_index_and_displacement(
            match12.p(),
            p1,
            1,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (M2 + B0) -> [p1, 1, B0, NULL]
        m2 = self.graph().new_node_with_2_nodes(m_op, p1, d2);
        let mut match13 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m2, b0));
        check_base_with_index_and_displacement(
            match13.p(),
            p1,
            1,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + M2) -> [P1, 1, NULL, D15]
        m2 = self.graph().new_node_with_2_nodes(m_op, p1, d2);
        let mut match14 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, m2));
        check_base_with_index_and_displacement(
            match14.p(),
            p1,
            1,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (M2 + D15) -> [P1, 1, NULL, D15]
        m2 = self.graph().new_node_with_2_nodes(m_op, p1, d2);
        let mut match15 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m2, d15));
        check_base_with_index_and_displacement(
            match15.p(),
            p1,
            1,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + S1) -> [p1, 1, B0, NULL]
        let mut match16 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, s1));
        check_base_with_index_and_displacement(
            match16.p(),
            p1,
            1,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S1 + B0) -> [p1, 1, B0, NULL]
        s1 = self.graph().new_node_with_2_nodes(s_op, p1, d1);
        let mut match17 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s1, b0));
        check_base_with_index_and_displacement(
            match17.p(),
            p1,
            1,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S1) -> [P1, 1, NULL, D15]
        s1 = self.graph().new_node_with_2_nodes(s_op, p1, d1);
        let mut match18 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, s1));
        check_base_with_index_and_displacement(
            match18.p(),
            p1,
            1,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (S1 + D15) -> [P1, 1, NULL, D15]
        s1 = self.graph().new_node_with_2_nodes(s_op, p1, d1);
        let mut match19 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s1, d15));
        check_base_with_index_and_displacement(
            match19.p(),
            p1,
            1,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + M4) -> [p1, 2, B0, NULL]
        let mut match20 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, m4));
        check_base_with_index_and_displacement(
            match20.p(),
            p1,
            2,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (M4 + B0) -> [p1, 2, B0, NULL]
        m4 = self.graph().new_node_with_2_nodes(m_op, p1, d4);
        let mut match21 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m4, b0));
        check_base_with_index_and_displacement(
            match21.p(),
            p1,
            2,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + M4) -> [p1, 2, NULL, D15]
        m4 = self.graph().new_node_with_2_nodes(m_op, p1, d4);
        let mut match22 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, m4));
        check_base_with_index_and_displacement(
            match22.p(),
            p1,
            2,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (M4 + D15) -> [p1, 2, NULL, D15]
        m4 = self.graph().new_node_with_2_nodes(m_op, p1, d4);
        let mut match23 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m4, d15));
        check_base_with_index_and_displacement(
            match23.p(),
            p1,
            2,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + S2) -> [p1, 2, B0, NULL]
        let mut match24 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, s2));
        check_base_with_index_and_displacement(
            match24.p(),
            p1,
            2,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S2 + B0) -> [p1, 2, B0, NULL]
        s2 = self.graph().new_node_with_2_nodes(s_op, p1, d2);
        let mut match25 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s2, b0));
        check_base_with_index_and_displacement(
            match25.p(),
            p1,
            2,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S2) -> [p1, 2, NULL, D15]
        s2 = self.graph().new_node_with_2_nodes(s_op, p1, d2);
        let mut match26 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, s2));
        check_base_with_index_and_displacement(
            match26.p(),
            p1,
            2,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (S2 + D15) -> [p1, 2, NULL, D15]
        s2 = self.graph().new_node_with_2_nodes(s_op, p1, d2);
        let mut match27 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s2, d15));
        check_base_with_index_and_displacement(
            match27.p(),
            p1,
            2,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + M8) -> [p1, 2, B0, NULL]
        let mut match28 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, m8));
        check_base_with_index_and_displacement(
            match28.p(),
            p1,
            3,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (M8 + B0) -> [p1, 2, B0, NULL]
        m8 = self.graph().new_node_with_2_nodes(m_op, p1, d8);
        let mut match29 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m8, b0));
        check_base_with_index_and_displacement(
            match29.p(),
            p1,
            3,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + M8) -> [p1, 2, NULL, D15]
        m8 = self.graph().new_node_with_2_nodes(m_op, p1, d8);
        let mut match30 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, m8));
        check_base_with_index_and_displacement(
            match30.p(),
            p1,
            3,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (M8 + D15) -> [p1, 2, NULL, D15]
        m8 = self.graph().new_node_with_2_nodes(m_op, p1, d8);
        let mut match31 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m8, d15));
        check_base_with_index_and_displacement(
            match31.p(),
            p1,
            3,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + S3) -> [p1, 2, B0, NULL]
        let mut match32 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, s3));
        check_base_with_index_and_displacement(
            match32.p(),
            p1,
            3,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S3 + B0) -> [p1, 2, B0, NULL]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        let mut match33 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s3, b0));
        check_base_with_index_and_displacement(
            match33.p(),
            p1,
            3,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S3) -> [p1, 2, NULL, D15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        let mut match34 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, s3));
        check_base_with_index_and_displacement(
            match34.p(),
            p1,
            3,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (S3 + D15) -> [p1, 2, NULL, D15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        let mut match35 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s3, d15));
        check_base_with_index_and_displacement(
            match35.p(),
            p1,
            3,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // 2 INPUT - NEGATIVE CASES

        // (M3 + B1) -> [B0, 0, M3, NULL]
        let mut match36 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b1, m3));
        check_base_with_index_and_displacement(
            match36.p(),
            m3,
            0,
            b1,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S4 + B1) -> [B0, 0, S4, NULL]
        let mut match37 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b1, s4));
        check_base_with_index_and_displacement(
            match37.p(),
            s4,
            0,
            b1,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // 3 INPUT

        // (D15 + S3) + B0 -> [p1, 2, b0, d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        let mut match38 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(
            a_op,
            self.graph().new_node_with_2_nodes(a_op, d15, s3),
            b0,
        ));
        check_base_with_index_and_displacement(match38.p(), p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // (B0 + D15) + S3 -> [p1, 2, b0, d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        let mut match39 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(
            a_op,
            self.graph().new_node_with_2_nodes(a_op, b0, d15),
            s3,
        ));
        check_base_with_index_and_displacement(match39.p(), p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // (S3 + B0) + D15 -> [p1, 2, b0, d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        let mut match40 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(
            a_op,
            self.graph().new_node_with_2_nodes(a_op, s3, b0),
            d15,
        ));
        check_base_with_index_and_displacement(match40.p(), p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // D15 + (S3 + B0) -> [p1, 2, b0, d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        let mut match41 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(
            a_op,
            d15,
            self.graph().new_node_with_2_nodes(a_op, s3, b0),
        ));
        check_base_with_index_and_displacement(match41.p(), p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // B0 + (D15 + S3) -> [p1, 2, b0, d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        let mut match42 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(
            a_op,
            b0,
            self.graph().new_node_with_2_nodes(a_op, d15, s3),
        ));
        check_base_with_index_and_displacement(match42.p(), p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // S3 + (B0 + D15) -> [p1, 2, b0, d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        let mut match43 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(
            a_op,
            s3,
            self.graph().new_node_with_2_nodes(a_op, b0, d15),
        ));
        check_base_with_index_and_displacement(match43.p(), p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // 2 INPUT with non-power of 2 scale

        // (M3 + D15) -> [p1, 1, p1, D15]
        m3 = self.graph().new_node_with_2_nodes(m_op, p1, d3);
        let mut match44 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m3, d15));
        check_base_with_index_and_displacement(match44.p(), p1, 1, p1, d15, DisplacementMode::PositiveDisplacement);
        // (M5 + D15) -> [p1, 2, p1, D15]
        m5 = self.graph().new_node_with_2_nodes(m_op, p1, d5);
        let mut match45 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m5, d15));
        check_base_with_index_and_displacement(match45.p(), p1, 2, p1, d15, DisplacementMode::PositiveDisplacement);
        // (M9 + D15) -> [p1, 3, p1, D15]
        m9 = self.graph().new_node_with_2_nodes(m_op, p1, d9);
        let mut match46 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m9, d15));
        check_base_with_index_and_displacement(match46.p(), p1, 3, p1, d15, DisplacementMode::PositiveDisplacement);
        // 3 INPUT negative cases: non-power of 2 scale but with a base

        // ((M3 + B0) + D15) -> [m3, 0, b0, D15]
        m3 = self.graph().new_node_with_2_nodes(m_op, p1, d3);
        let mut temp = self.graph().new_node_with_2_nodes(a_op, m3, b0);
        let mut match47 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, temp, d15));
        check_base_with_index_and_displacement(match47.p(), m3, 0, b0, d15, DisplacementMode::PositiveDisplacement);
        // (M3 + (B0 + D15)) -> [m3, 0, b0, D15]
        m3 = self.graph().new_node_with_2_nodes(m_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(a_op, d15, b0);
        let mut match48 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m3, temp));
        check_base_with_index_and_displacement(match48.p(), m3, 0, b0, d15, DisplacementMode::PositiveDisplacement);
        // ((B0 + M3) + D15) -> [m3, 0, b0, D15]
        m3 = self.graph().new_node_with_2_nodes(m_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(a_op, b0, m3);
        let mut match49 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, temp, d15));
        check_base_with_index_and_displacement(match49.p(), m3, 0, b0, d15, DisplacementMode::PositiveDisplacement);
        // (M3 + (D15 + B0)) -> [m3, 0, b0, D15]
        m3 = self.graph().new_node_with_2_nodes(m_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(a_op, b0, d15);
        let mut match50 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m3, temp));
        check_base_with_index_and_displacement(match50.p(), m3, 0, b0, d15, DisplacementMode::PositiveDisplacement);
        // S3 + (B0 - D15) -> [p1, 2, b0, d15, true]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        let mut match51 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(
            a_op,
            s3,
            self.graph().new_node_with_2_nodes(sub_op, b0, d15),
        ));
        check_base_with_index_and_displacement(match51.p(), p1, 3, b0, d15, DisplacementMode::NegativeDisplacement);
        // B0 + (B1 - D15) -> [p1, 2, b0, d15, true]
        let mut match52 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(
            a_op,
            b0,
            self.graph().new_node_with_2_nodes(sub_op, b1, d15),
        ));
        check_base_with_index_and_displacement(match52.p(), b1, 0, b0, d15, DisplacementMode::NegativeDisplacement);
        // (B0 - D15) + S3 -> [p1, 2, b0, d15, true]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        let mut match53 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(
            a_op,
            self.graph().new_node_with_2_nodes(sub_op, b0, d15),
            s3,
        ));
        check_base_with_index_and_displacement(match53.p(), p1, 3, b0, d15, DisplacementMode::NegativeDisplacement);
        // 4 INPUT - with addressing operand uses

        // (B0 + M1) -> [p1, 0, B0, NULL]
        m1 = self.graph().new_node_with_2_nodes(m_op, p1, d1);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m1,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m1,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m1, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m1, d0);
        let mut match54 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, m1));
        check_base_with_index_and_displacement(
            match54.p(),
            p1,
            0,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (M1 + B0) -> [p1, 0, B0, NULL]
        m1 = self.graph().new_node_with_2_nodes(m_op, p1, d1);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m1,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m1,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m1, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m1, d0);
        let mut match55 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m1, b0));
        check_base_with_index_and_displacement(
            match55.p(),
            p1,
            0,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + M1) -> [P1, 0, NULL, D15]
        m1 = self.graph().new_node_with_2_nodes(m_op, p1, d1);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m1,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m1,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m1, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m1, d0);
        let mut match56 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, m1));
        check_base_with_index_and_displacement(
            match56.p(),
            p1,
            0,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (M1 + D15) -> [P1, 0, NULL, D15]
        m1 = self.graph().new_node_with_2_nodes(m_op, p1, d1);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m1,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m1,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m1, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m1, d0);
        let mut match57 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m1, d15));
        check_base_with_index_and_displacement(
            match57.p(),
            p1,
            0,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + S0) -> [p1, 0, B0, NULL]
        s0 = self.graph().new_node_with_2_nodes(s_op, p1, d0);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s0,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s0, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s0, d0);
        let mut match58 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, s0));
        check_base_with_index_and_displacement(
            match58.p(),
            p1,
            0,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S0 + B0) -> [p1, 0, B0, NULL]
        s0 = self.graph().new_node_with_2_nodes(s_op, p1, d0);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s0,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s0, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s0, d0);
        let mut match59 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s0, b0));
        check_base_with_index_and_displacement(
            match59.p(),
            p1,
            0,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S0) -> [P1, 0, NULL, D15]
        s0 = self.graph().new_node_with_2_nodes(s_op, p1, d0);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s0,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s0, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s0, d0);
        let mut match60 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, s0));
        check_base_with_index_and_displacement(
            match60.p(),
            p1,
            0,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (S0 + D15) -> [P1, 0, NULL, D15]
        s0 = self.graph().new_node_with_2_nodes(s_op, p1, d0);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s0,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s0, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s0, d0);
        let mut match61 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s0, d15));
        check_base_with_index_and_displacement(
            match61.p(),
            p1,
            0,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + M2) -> [p1, 1, B0, NULL]
        m2 = self.graph().new_node_with_2_nodes(m_op, p1, d2);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m2,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m2,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m2, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m2, d0);
        let mut match62 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, m2));
        check_base_with_index_and_displacement(
            match62.p(),
            p1,
            1,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (M2 + B0) -> [p1, 1, B0, NULL]
        m2 = self.graph().new_node_with_2_nodes(m_op, p1, d2);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m2,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m2,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m2, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m2, d0);
        let mut match63 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m2, b0));
        check_base_with_index_and_displacement(
            match63.p(),
            p1,
            1,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + M2) -> [P1, 1, NULL, D15]
        m2 = self.graph().new_node_with_2_nodes(m_op, p1, d2);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m2,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m2,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m2, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m2, d0);
        let mut match64 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, m2));
        check_base_with_index_and_displacement(
            match64.p(),
            p1,
            1,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (M2 + D15) -> [P1, 1, NULL, D15]
        m2 = self.graph().new_node_with_2_nodes(m_op, p1, d2);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m2,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m2,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m2, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m2, d0);
        let mut match65 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m2, d15));
        check_base_with_index_and_displacement(
            match65.p(),
            p1,
            1,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + S1) -> [p1, 1, B0, NULL]
        s1 = self.graph().new_node_with_2_nodes(s_op, p1, d1);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s1,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s1,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s1, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s1, d0);
        let mut match66 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, s1));
        check_base_with_index_and_displacement(
            match66.p(),
            p1,
            1,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S1 + B0) -> [p1, 1, B0, NULL]
        s1 = self.graph().new_node_with_2_nodes(s_op, p1, d1);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s1,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s1,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s1, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s1, d0);
        let mut match67 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s1, b0));
        check_base_with_index_and_displacement(
            match67.p(),
            p1,
            1,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S1) -> [P1, 1, NULL, D15]
        s1 = self.graph().new_node_with_2_nodes(s_op, p1, d1);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s1,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s1,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s1, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s1, d0);
        let mut match68 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, s1));
        check_base_with_index_and_displacement(
            match68.p(),
            p1,
            1,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (S1 + D15) -> [P1, 1, NULL, D15]
        s1 = self.graph().new_node_with_2_nodes(s_op, p1, d1);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s1,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s1,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s1, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s1, d0);
        let mut match69 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s1, d15));
        check_base_with_index_and_displacement(
            match69.p(),
            p1,
            1,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + M4) -> [p1, 2, B0, NULL]
        m4 = self.graph().new_node_with_2_nodes(m_op, p1, d4);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m4,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m4,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m4, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m4, d0);
        let mut match70 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, m4));
        check_base_with_index_and_displacement(
            match70.p(),
            p1,
            2,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (M4 + B0) -> [p1, 2, B0, NULL]
        m4 = self.graph().new_node_with_2_nodes(m_op, p1, d4);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m4,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m4,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m4, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m4, d0);
        let mut match71 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m4, b0));
        check_base_with_index_and_displacement(
            match71.p(),
            p1,
            2,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + M4) -> [p1, 2, NULL, D15]
        m4 = self.graph().new_node_with_2_nodes(m_op, p1, d4);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m4,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m4,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m4, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m4, d0);
        let mut match72 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, m4));
        check_base_with_index_and_displacement(
            match72.p(),
            p1,
            2,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (M4 + D15) -> [p1, 2, NULL, D15]
        m4 = self.graph().new_node_with_2_nodes(m_op, p1, d4);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m4,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m4,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m4, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m4, d0);
        let mut match73 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m4, d15));
        check_base_with_index_and_displacement(
            match73.p(),
            p1,
            2,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + S2) -> [p1, 2, B0, NULL]
        s2 = self.graph().new_node_with_2_nodes(s_op, p1, d2);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s2,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s2,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s2, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s2, d0);
        let mut match74 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, s2));
        check_base_with_index_and_displacement(
            match74.p(),
            p1,
            2,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S2 + B0) -> [p1, 2, B0, NULL]
        s2 = self.graph().new_node_with_2_nodes(s_op, p1, d2);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s2,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s2,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s2, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s2, d0);
        let mut match75 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s2, b0));
        check_base_with_index_and_displacement(
            match75.p(),
            p1,
            2,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S2) -> [p1, 2, NULL, D15]
        s2 = self.graph().new_node_with_2_nodes(s_op, p1, d2);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s2,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s2,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s2, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s2, d0);
        let mut match76 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, s2));
        check_base_with_index_and_displacement(
            match76.p(),
            p1,
            2,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (S2 + D15) -> [p1, 2, NULL, D15]
        s2 = self.graph().new_node_with_2_nodes(s_op, p1, d2);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s2,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s2,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s2, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s2, d0);
        let mut match77 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s2, d15));
        check_base_with_index_and_displacement(
            match77.p(),
            p1,
            2,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + M8) -> [p1, 2, B0, NULL]
        m8 = self.graph().new_node_with_2_nodes(m_op, p1, d8);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m8,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m8,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m8, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m8, d0);
        let mut match78 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, m8));
        check_base_with_index_and_displacement(
            match78.p(),
            p1,
            3,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (M8 + B0) -> [p1, 2, B0, NULL]
        m8 = self.graph().new_node_with_2_nodes(m_op, p1, d8);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m8,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m8,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m8, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m8, d0);
        let mut match79 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m8, b0));
        check_base_with_index_and_displacement(
            match79.p(),
            p1,
            3,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + M8) -> [p1, 2, NULL, D15]
        m8 = self.graph().new_node_with_2_nodes(m_op, p1, d8);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m8,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m8,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m8, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m8, d0);
        let mut match80 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, m8));
        check_base_with_index_and_displacement(
            match80.p(),
            p1,
            3,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (M8 + D15) -> [p1, 2, NULL, D15]
        m8 = self.graph().new_node_with_2_nodes(m_op, p1, d8);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            m8,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            m8,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), m8, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), m8, d0);
        let mut match81 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m8, d15));
        check_base_with_index_and_displacement(
            match81.p(),
            p1,
            3,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + S3) -> [p1, 2, B0, NULL]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s3,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s3,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s3, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s3, d0);
        let mut match82 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, s3));
        check_base_with_index_and_displacement(
            match82.p(),
            p1,
            3,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S3 + B0) -> [p1, 2, B0, NULL]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s3,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s3,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s3, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s3, d0);
        let mut match83 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s3, b0));
        check_base_with_index_and_displacement(
            match83.p(),
            p1,
            3,
            b0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S3) -> [p1, 2, NULL, D15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s3,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s3,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s3, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s3, d0);
        let mut match84 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, s3));
        check_base_with_index_and_displacement(
            match84.p(),
            p1,
            3,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (S3 + D15) -> [p1, 2, NULL, D15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            s3,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            s3,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), s3, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), s3, d0);
        let mut match85 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s3, d15));
        check_base_with_index_and_displacement(
            match85.p(),
            p1,
            3,
            Ptr::null(),
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S3) + B0 -> [p1, 2, b0, d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(a_op, d15, s3);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            temp,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            temp,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), temp, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), temp, d0);
        let mut match86 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, temp, b0));
        check_base_with_index_and_displacement(match86.p(), p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // (B0 + D15) + S3 -> [p1, 2, b0, d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(a_op, b0, d15);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            temp,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            temp,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), temp, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), temp, d0);
        let mut match87 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, temp, s3));
        check_base_with_index_and_displacement(match87.p(), p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // (S3 + B0) + D15 -> [NULL, 0, (s3 + b0), d15]
        // Avoid changing simple addressing to complex addressing
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(a_op, s3, b0);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            temp,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            temp,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), temp, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), temp, d0);
        let mut match88 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, temp, d15));
        check_base_with_index_and_displacement(
            match88.p(),
            Ptr::null(),
            0,
            temp,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // D15 + (S3 + B0) -> [NULL, 0, (s3 + b0), d15]
        // Avoid changing simple addressing to complex addressing
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(a_op, s3, b0);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            temp,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            temp,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), temp, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), temp, d0);
        let mut match89 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, temp));
        check_base_with_index_and_displacement(
            match89.p(),
            Ptr::null(),
            0,
            temp,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // B0 + (D15 + S3) -> [p1, 2, b0, d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(a_op, d15, s3);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            temp,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            temp,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), temp, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), temp, d0);
        let mut match90 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, temp));
        check_base_with_index_and_displacement(match90.p(), p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // S3 + (B0 + D15) -> [p1, 2, b0, d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(a_op, b0, d15);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            temp,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            temp,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), temp, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), temp, d0);
        let mut match91 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s3, temp));
        check_base_with_index_and_displacement(match91.p(), p1, 3, b0, d15, DisplacementMode::PositiveDisplacement);
        // S3 + (B0 - D15) -> [p1, 2, b0, d15, true]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(sub_op, b0, d15);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            temp,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            temp,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), temp, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), temp, d0);
        let mut match92 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s3, temp));
        check_base_with_index_and_displacement(match92.p(), p1, 3, b0, d15, DisplacementMode::NegativeDisplacement);
        // B0 + (B1 - D15) -> [p1, 2, b0, d15, true]
        temp = self.graph().new_node_with_2_nodes(sub_op, b1, d15);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            temp,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            temp,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), temp, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), temp, d0);
        let mut match93 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, temp));
        check_base_with_index_and_displacement(match93.p(), b1, 0, b0, d15, DisplacementMode::NegativeDisplacement);
        // (B0 - D15) + S3 -> [p1, 2, b0, d15, true]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(sub_op, b0, d15);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            temp,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            temp,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), temp, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), temp, d0);
        let mut match94 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, temp, s3));
        check_base_with_index_and_displacement(match94.p(), p1, 3, b0, d15, DisplacementMode::NegativeDisplacement);
        // (B0 + B1) + D15 -> [NULL, 0, (b0 + b1), d15]
        // Avoid changing simple addressing to complex addressing
        temp = self.graph().new_node_with_2_nodes(a_op, b0, b1);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            temp,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            temp,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), temp, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), temp, d0);
        let mut match95 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, temp, d15));
        check_base_with_index_and_displacement(
            match95.p(),
            Ptr::null(),
            0,
            temp,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // D15 + (B0 + B1) -> [NULL, 0, (b0 + b1), d15]
        // Avoid changing simple addressing to complex addressing
        temp = self.graph().new_node_with_2_nodes(a_op, b0, b1);
        self.graph().new_node_with_4_nodes(
            self.machine().load(MachineType::Int32()),
            temp,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            temp,
            d0,
            d0,
            self.graph().start(),
            self.graph().start(),
        );
        self.graph().new_node_with_2_nodes(self.machine().int32_add(), temp, d0);
        self.graph().new_node_with_2_nodes(self.machine().int64_add(), temp, d0);
        let mut match96 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, temp));
        check_base_with_index_and_displacement(
            match96.p(),
            Ptr::null(),
            0,
            temp,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // 5 INPUT - with none-addressing operand uses

        // (B0 + M1) -> [b0, 0, m1, NULL]
        m1 = self.graph().new_node_with_2_nodes(m_op, p1, d1);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m1,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match97 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, m1));
        check_base_with_index_and_displacement(
            match97.p(),
            b0,
            0,
            m1,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (M1 + B0) -> [b0, 0, m1, NULL]
        m1 = self.graph().new_node_with_2_nodes(m_op, p1, d1);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m1,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match98 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m1, b0));
        check_base_with_index_and_displacement(
            match98.p(),
            b0,
            0,
            m1,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + M1) -> [NULL, 0, m1, d15]
        m1 = self.graph().new_node_with_2_nodes(m_op, p1, d1);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m1,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match99 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, m1));
        check_base_with_index_and_displacement(
            match99.p(),
            Ptr::null(),
            0,
            m1,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (M1 + D15) -> [NULL, 0, m1, d15]
        m1 = self.graph().new_node_with_2_nodes(m_op, p1, d1);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m1,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match100 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m1, d15));
        check_base_with_index_and_displacement(
            match100.p(),
            Ptr::null(),
            0,
            m1,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + S0) -> [b0, 0, s0, NULL]
        s0 = self.graph().new_node_with_2_nodes(s_op, p1, d0);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s0,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match101 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, s0));
        check_base_with_index_and_displacement(
            match101.p(),
            b0,
            0,
            s0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S0 + B0) -> [b0, 0, s0, NULL]
        s0 = self.graph().new_node_with_2_nodes(s_op, p1, d0);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s0,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match102 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s0, b0));
        check_base_with_index_and_displacement(
            match102.p(),
            b0,
            0,
            s0,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S0) -> [NULL, 0, s0, d15]
        s0 = self.graph().new_node_with_2_nodes(s_op, p1, d0);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s0,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match103 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, s0));
        check_base_with_index_and_displacement(
            match103.p(),
            Ptr::null(),
            0,
            s0,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (S0 + D15) -> [NULL, 0, s0, d15]
        s0 = self.graph().new_node_with_2_nodes(s_op, p1, d0);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s0,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match104 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s0, d15));
        check_base_with_index_and_displacement(
            match104.p(),
            Ptr::null(),
            0,
            s0,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + M2) -> [b0, 0, m2, NULL]
        m2 = self.graph().new_node_with_2_nodes(m_op, p1, d2);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m2,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match105 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, m2));
        check_base_with_index_and_displacement(
            match105.p(),
            b0,
            0,
            m2,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (M2 + B0) -> [b0, 0, m2, NULL]
        m2 = self.graph().new_node_with_2_nodes(m_op, p1, d2);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m2,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match106 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m2, b0));
        check_base_with_index_and_displacement(
            match106.p(),
            b0,
            0,
            m2,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + M2) -> [NULL, 0, m2, d15]
        m2 = self.graph().new_node_with_2_nodes(m_op, p1, d2);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m2,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match107 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, m2));
        check_base_with_index_and_displacement(
            match107.p(),
            Ptr::null(),
            0,
            m2,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (M2 + D15) -> [NULL, 0, m2, d15]
        m2 = self.graph().new_node_with_2_nodes(m_op, p1, d2);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m2,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match108 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m2, d15));
        check_base_with_index_and_displacement(
            match108.p(),
            Ptr::null(),
            0,
            m2,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + S1) -> [b0, 0, s1, NULL]
        s1 = self.graph().new_node_with_2_nodes(s_op, p1, d1);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s1,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match109 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, s1));
        check_base_with_index_and_displacement(
            match109.p(),
            b0,
            0,
            s1,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S1 + B0) -> [b0, 0, s1, NULL]
        s1 = self.graph().new_node_with_2_nodes(s_op, p1, d1);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s1,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match110 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s1, b0));
        check_base_with_index_and_displacement(
            match110.p(),
            b0,
            0,
            s1,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S1) -> [NULL, 0, s1, d15]
        s1 = self.graph().new_node_with_2_nodes(s_op, p1, d1);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s1,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match111 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, s1));
        check_base_with_index_and_displacement(
            match111.p(),
            Ptr::null(),
            0,
            s1,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (S1 + D15) -> [NULL, 0, s1, d15]
        s1 = self.graph().new_node_with_2_nodes(s_op, p1, d1);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s1,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match112 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s1, d15));
        check_base_with_index_and_displacement(
            match112.p(),
            Ptr::null(),
            0,
            s1,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + M4) -> [b0, 0, m4, NULL]
        m4 = self.graph().new_node_with_2_nodes(m_op, p1, d4);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m4,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match113 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, m4));
        check_base_with_index_and_displacement(
            match113.p(),
            b0,
            0,
            m4,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (M4 + B0) -> [b0, 0, m4, NULL]
        m4 = self.graph().new_node_with_2_nodes(m_op, p1, d4);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m4,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match114 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m4, b0));
        check_base_with_index_and_displacement(
            match114.p(),
            b0,
            0,
            m4,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + M4) -> [NULL, 0, m4, d15]
        m4 = self.graph().new_node_with_2_nodes(m_op, p1, d4);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m4,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match115 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, m4));
        check_base_with_index_and_displacement(
            match115.p(),
            Ptr::null(),
            0,
            m4,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (M4 + D15) -> [NULL, 0, m4, d15]
        m4 = self.graph().new_node_with_2_nodes(m_op, p1, d4);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m4,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match116 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m4, d15));
        check_base_with_index_and_displacement(
            match116.p(),
            Ptr::null(),
            0,
            m4,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + S2) -> [b0, 0, s2, NULL]
        s2 = self.graph().new_node_with_2_nodes(s_op, p1, d2);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s2,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match117 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, s2));
        check_base_with_index_and_displacement(
            match117.p(),
            b0,
            0,
            s2,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S2 + B0) -> [b0, 0, s2, NULL]
        s2 = self.graph().new_node_with_2_nodes(s_op, p1, d2);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s2,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match118 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s2, b0));
        check_base_with_index_and_displacement(
            match118.p(),
            b0,
            0,
            s2,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S2) -> [NULL, 0, s2, d15]
        s2 = self.graph().new_node_with_2_nodes(s_op, p1, d2);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s2,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match119 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, s2));
        check_base_with_index_and_displacement(
            match119.p(),
            Ptr::null(),
            0,
            s2,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (S2 + D15) -> [NULL, 0, s2, d15]
        s2 = self.graph().new_node_with_2_nodes(s_op, p1, d2);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s2,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match120 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s2, d15));
        check_base_with_index_and_displacement(
            match120.p(),
            Ptr::null(),
            0,
            s2,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + M8) -> [b0, 0, m8, NULL]
        m8 = self.graph().new_node_with_2_nodes(m_op, p1, d8);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m8,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match121 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, m8));
        check_base_with_index_and_displacement(
            match121.p(),
            b0,
            0,
            m8,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (M8 + B0) -> [b0, 0, m8, NULL]
        m8 = self.graph().new_node_with_2_nodes(m_op, p1, d8);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m8,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match122 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m8, b0));
        check_base_with_index_and_displacement(
            match122.p(),
            b0,
            0,
            m8,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + M8) -> [NULL, 0, m8, d15]
        m8 = self.graph().new_node_with_2_nodes(m_op, p1, d8);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m8,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match123 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, m8));
        check_base_with_index_and_displacement(
            match123.p(),
            Ptr::null(),
            0,
            m8,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (M8 + D15) -> [NULL, 0, m8, d15]
        m8 = self.graph().new_node_with_2_nodes(m_op, p1, d8);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            m8,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match124 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, m8, d15));
        check_base_with_index_and_displacement(
            match124.p(),
            Ptr::null(),
            0,
            m8,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + S3) -> [b0, 0, s3, NULL]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s3,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match125 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, s3));
        check_base_with_index_and_displacement(
            match125.p(),
            b0,
            0,
            s3,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S3 + B0) -> [b0, 0, s3, NULL]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s3,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match126 = BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s3, b0));
        check_base_with_index_and_displacement(
            match126.p(),
            b0,
            0,
            s3,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S3) -> [NULL, 0, s3, d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s3,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match127 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, s3));
        check_base_with_index_and_displacement(
            match127.p(),
            Ptr::null(),
            0,
            s3,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (S3 + D15) -> [NULL, 0, s3, d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            s3,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match128 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s3, d15));
        check_base_with_index_and_displacement(
            match128.p(),
            Ptr::null(),
            0,
            s3,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // (D15 + S3) + B0 -> [b0, 0, (D15 + S3), NULL]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(a_op, d15, s3);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            temp,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match129 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, temp, b0));
        check_base_with_index_and_displacement(
            match129.p(),
            b0,
            0,
            temp,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + D15) + S3 -> [p1, 3, (B0 + D15), NULL]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(a_op, b0, d15);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            temp,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match130 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, temp, s3));
        check_base_with_index_and_displacement(
            match130.p(),
            p1,
            3,
            temp,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (S3 + B0) + D15 -> [NULL, 0, (S3 + B0), d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(a_op, s3, b0);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            temp,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match131 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, temp, d15));
        check_base_with_index_and_displacement(
            match131.p(),
            Ptr::null(),
            0,
            temp,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // D15 + (S3 + B0) -> [NULL, 0, (S3 + B0), d15]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(a_op, s3, b0);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            temp,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match132 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, temp));
        check_base_with_index_and_displacement(
            match132.p(),
            Ptr::null(),
            0,
            temp,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // B0 + (D15 + S3) -> [b0, 0, (D15 + S3), NULL]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(a_op, d15, s3);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            temp,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match133 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, temp));
        check_base_with_index_and_displacement(
            match133.p(),
            b0,
            0,
            temp,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // S3 + (B0 + D15) -> [p1, 3, (B0 + D15), NULL]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(a_op, b0, d15);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            temp,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match134 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s3, temp));
        check_base_with_index_and_displacement(
            match134.p(),
            p1,
            3,
            temp,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // S3 + (B0 - D15) -> [p1, 3, (B0 - D15), NULL]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(sub_op, b0, d15);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            temp,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match135 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, s3, temp));
        check_base_with_index_and_displacement(
            match135.p(),
            p1,
            3,
            temp,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // B0 + (B1 - D15) -> [b0, 0, (B1 - D15), NULL]
        temp = self.graph().new_node_with_2_nodes(sub_op, b1, d15);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            temp,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match136 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, b0, temp));
        check_base_with_index_and_displacement(
            match136.p(),
            b0,
            0,
            temp,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 - D15) + S3 -> [p1, 3, temp, NULL]
        s3 = self.graph().new_node_with_2_nodes(s_op, p1, d3);
        temp = self.graph().new_node_with_2_nodes(sub_op, b0, d15);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            temp,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match137 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, temp, s3));
        check_base_with_index_and_displacement(
            match137.p(),
            p1,
            3,
            temp,
            Ptr::null(),
            DisplacementMode::PositiveDisplacement,
        );
        // (B0 + B1) + D15 -> [NULL, 0, (B0 + B1), d15]
        temp = self.graph().new_node_with_2_nodes(a_op, b0, b1);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            temp,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match138 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, temp, d15));
        check_base_with_index_and_displacement(
            match138.p(),
            Ptr::null(),
            0,
            temp,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
        // D15 + (B0 + B1) -> [NULL, 0, (B0 + B1), d15]
        temp = self.graph().new_node_with_2_nodes(a_op, b0, b1);
        self.graph().new_node_with_5_nodes(
            self.machine().store(rep),
            b0,
            d0,
            temp,
            self.graph().start(),
            self.graph().start(),
        );
        let mut match139 =
            BaseWithIndexAndDisplacement64Matcher::new(self.graph().new_node_with_2_nodes(a_op, d15, temp));
        check_base_with_index_and_displacement(
            match139.p(),
            Ptr::null(),
            0,
            temp,
            d15,
            DisplacementMode::PositiveDisplacement,
        );
    }
}

pub static NODE_MATCHER_TEST_SCALED_WITH_OFFSET64_MATCHER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_matcher_test_scaled_with_offset64_matcher_test_test_info() {
    *NODE_MATCHER_TEST_SCALED_WITH_OFFSET64_MATCHER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NodeMatcherTest".p(), rt::zeroed!(allocator<i8>))).0), c"ScaledWithOffset64Matcher".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/node-matchers-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1005)).0), get_type_id_node_matcher_test(), SuiteApiResolver::<NodeMatcherTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-matchers-unittest.cc".p(), 1005), SuiteApiResolver::<NodeMatcherTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-matchers-unittest.cc".p(), 1005), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNodeMatcherTestScaledWithOffset64MatcherTest>(TestFactoryImpl::<NodeMatcherTestScaledWithOffset64MatcherTest>::new_node_matcher_test_scaled_with_offset64_matcher_test())).0).release().cast())
    };
}

impl NodeMatcherTestScaledWithOffset64MatcherTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeMatcherTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(NODE_MATCHER_TEST_SCALED_WITH_OFFSET64_MATCHER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeMatcherTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodeMatcherTestScaledWithOffset64MatcherTestVtable {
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
pub struct NodeMatcherTestBranchMatcherMatchTest {
    pub base: NodeMatcherTest,
}

rt::derives!(NodeMatcherTestBranchMatcherMatchTest, base: NodeMatcherTest);

impl NodeMatcherTestBranchMatcherMatchTest {
    pub unsafe fn test_body(&self) {
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        {
            let branch = self.graph().new_node_with_2_nodes(
                self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
                zero,
                self.graph().start(),
            );
            let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
            let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
            rt::local!(matcher = BranchMatcher::construct(branch));
            expect_true!(
                matcher.matched(),
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                c"matcher.Matched()",
                2021
            );
            expect_eq_4!(
                branch.p(),
                Ptr::to(&mut matcher.branch()),
                c"branch",
                c"matcher.Branch()",
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                2022
            );
            expect_eq_4!(
                if_true.p(),
                Ptr::to(&mut matcher.if_true()),
                c"if_true",
                c"matcher.IfTrue()",
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                2023
            );
            expect_eq_5!(
                if_false.p(),
                Ptr::to(&mut matcher.if_false()),
                c"if_false",
                c"matcher.IfFalse()",
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                2024
            );
        }
        {
            let branch = self.graph().new_node_with_2_nodes(
                self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
                zero,
                self.graph().start(),
            );
            let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
            let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
            rt::local!(matcher = BranchMatcher::construct(branch));
            expect_true!(
                matcher.matched(),
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                c"matcher.Matched()",
                2032
            );
            expect_eq_4!(
                branch.p(),
                Ptr::to(&mut matcher.branch()),
                c"branch",
                c"matcher.Branch()",
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                2033
            );
            expect_eq_4!(
                if_true.p(),
                Ptr::to(&mut matcher.if_true()),
                c"if_true",
                c"matcher.IfTrue()",
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                2034
            );
            expect_eq_5!(
                if_false.p(),
                Ptr::to(&mut matcher.if_false()),
                c"if_false",
                c"matcher.IfFalse()",
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                2035
            );
        }
        let branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            zero,
            self.graph().start(),
        );
        let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
        self.graph().new_node_with_node(self.common().if_value(33, 0, BranchHint::None), branch);
        rt::local!(matcher = BranchMatcher::construct(branch));
        expect_true!(
            matcher.matched(),
            c"../../test/unittests/compiler/node-matchers-unittest.cc",
            c"matcher.Matched()",
            2044
        );
        expect_eq_4!(
            branch.p(),
            Ptr::to(&mut matcher.branch()),
            c"branch",
            c"matcher.Branch()",
            c"../../test/unittests/compiler/node-matchers-unittest.cc",
            2045
        );
        expect_eq_4!(
            if_true.p(),
            Ptr::to(&mut matcher.if_true()),
            c"if_true",
            c"matcher.IfTrue()",
            c"../../test/unittests/compiler/node-matchers-unittest.cc",
            2046
        );
        expect_eq_5!(
            if_false.p(),
            Ptr::to(&mut matcher.if_false()),
            c"if_false",
            c"matcher.IfFalse()",
            c"../../test/unittests/compiler/node-matchers-unittest.cc",
            2047
        );
    }
}

pub static NODE_MATCHER_TEST_BRANCH_MATCHER_MATCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_matcher_test_branch_matcher_match_test_test_info() {
    *NODE_MATCHER_TEST_BRANCH_MATCHER_MATCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NodeMatcherTest".p(), rt::zeroed!(allocator<i8>))).0), c"BranchMatcher_match".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/node-matchers-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2013)).0), get_type_id_node_matcher_test(), SuiteApiResolver::<NodeMatcherTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-matchers-unittest.cc".p(), 2013), SuiteApiResolver::<NodeMatcherTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-matchers-unittest.cc".p(), 2013), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNodeMatcherTestBranchMatcherMatchTest>(TestFactoryImpl::<NodeMatcherTestBranchMatcherMatchTest>::new_node_matcher_test_branch_matcher_match_test())).0).release().cast())
    };
}

impl NodeMatcherTestBranchMatcherMatchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeMatcherTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(NODE_MATCHER_TEST_BRANCH_MATCHER_MATCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeMatcherTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodeMatcherTestBranchMatcherMatchTestVtable {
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
pub struct NodeMatcherTestBranchMatcherFailTest {
    pub base: NodeMatcherTest,
}

rt::derives!(NodeMatcherTestBranchMatcherFailTest, base: NodeMatcherTest);

impl NodeMatcherTestBranchMatcherFailTest {
    pub unsafe fn test_body(&self) {
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        {
            let branch = self.graph().new_node_with_2_nodes(
                self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
                zero,
                self.graph().start(),
            );
            self.graph().new_node_with_node(self.common().if_true(), branch);
            rt::local!(matcher = BranchMatcher::construct(branch));
            expect_false_2!(
                matcher.matched(),
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                c"matcher.Matched()",
                2060
            );
        }
        {
            let branch = self.graph().new_node_with_2_nodes(
                self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
                zero,
                self.graph().start(),
            );
            self.graph().new_node_with_node(self.common().if_false(), branch);
            rt::local!(matcher = BranchMatcher::construct(branch));
            expect_false_2!(
                matcher.matched(),
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                c"matcher.Matched()",
                2068
            );
        }
        {
            rt::local!(matcher = BranchMatcher::construct(zero));
            expect_false_2!(
                matcher.matched(),
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                c"matcher.Matched()",
                2074
            );
        }
        {
            let branch = self.graph().new_node_with_2_nodes(
                self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
                zero,
                self.graph().start(),
            );
            let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
            let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        let t = rt::room!(BranchMatcher);
                        t.construct(branch);
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(t.matched()),
                            expected_result: true,
                        }
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"BranchMatcher(branch).Matched()".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            2081,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        let t = rt::room!(BranchMatcher);
                        t.construct(if_true);
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(t.matched()),
                            expected_result: false,
                        }
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"BranchMatcher(if_true).Matched()".p(),
                            c"true".p(),
                            c"false".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            2082,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    let t = rt::room!(BranchMatcher);
                    t.construct(if_false);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(t.matched()),
                        expected_result: false,
                    }
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"BranchMatcher(if_false).Matched()".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        2083,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            let sw = self.graph().new_node_with_2_nodes(self.common().switch(5), zero, self.graph().start());
            let if_true = self.graph().new_node_with_node(self.common().if_true(), sw);
            let if_false = self.graph().new_node_with_node(self.common().if_false(), sw);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        let t = rt::room!(BranchMatcher);
                        t.construct(sw);
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(t.matched()),
                            expected_result: false,
                        }
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"BranchMatcher(sw).Matched()".p(),
                            c"true".p(),
                            c"false".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            2090,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        let t = rt::room!(BranchMatcher);
                        t.construct(if_true);
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(t.matched()),
                            expected_result: false,
                        }
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"BranchMatcher(if_true).Matched()".p(),
                            c"true".p(),
                            c"false".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            2091,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    let t = rt::room!(BranchMatcher);
                    t.construct(if_false);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(t.matched()),
                        expected_result: false,
                    }
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"BranchMatcher(if_false).Matched()".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        2092,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        let branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            zero,
            self.graph().start(),
        );
        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
        let if_value = self.graph().new_node_with_node(self.common().if_value(2, 0, BranchHint::None), branch);
        rt::local!(matcher = BranchMatcher::construct(branch));
        expect_false!(
            matcher.matched(),
            c"../../test/unittests/compiler/node-matchers-unittest.cc",
            c"matcher.Matched()",
            2100
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    let t = rt::room!(BranchMatcher);
                    t.construct(if_true);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(t.matched()),
                        expected_result: false,
                    }
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"BranchMatcher(if_true).Matched()".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        2101,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = {
                let t = rt::room!(BranchMatcher);
                t.construct(if_value);
                AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(t.matched()),
                    expected_result: false,
                }
            }
        );
        if !gtest_are_.to_bool() {
            rt::object!(t = Message::construct());
            let a = string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc");
            rt::object!(
                string,
                t_2 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"BranchMatcher(if_value).Matched()".p(),
                    c"true".p(),
                    c"false".p()
                )
            );
            rt::object!(
                t_3 = AssertHelper::construct_string_view(
                    TestPartResultType::NonFatalFailure,
                    a,
                    2102,
                    t_2.to_basic_string_view()
                )
            );
            t_3.assign(t);
        }
    }
}

pub static NODE_MATCHER_TEST_BRANCH_MATCHER_FAIL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_matcher_test_branch_matcher_fail_test_test_info() {
    *NODE_MATCHER_TEST_BRANCH_MATCHER_FAIL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NodeMatcherTest".p(), rt::zeroed!(allocator<i8>))).0), c"BranchMatcher_fail".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/node-matchers-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2053)).0), get_type_id_node_matcher_test(), SuiteApiResolver::<NodeMatcherTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-matchers-unittest.cc".p(), 2053), SuiteApiResolver::<NodeMatcherTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-matchers-unittest.cc".p(), 2053), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNodeMatcherTestBranchMatcherFailTest>(TestFactoryImpl::<NodeMatcherTestBranchMatcherFailTest>::new_node_matcher_test_branch_matcher_fail_test())).0).release().cast())
    };
}

impl NodeMatcherTestBranchMatcherFailTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeMatcherTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(NODE_MATCHER_TEST_BRANCH_MATCHER_FAIL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeMatcherTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodeMatcherTestBranchMatcherFailTestVtable {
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
pub struct NodeMatcherTestDiamondMatcherMatchTest {
    pub base: NodeMatcherTest,
}

rt::derives!(NodeMatcherTestDiamondMatcherMatchTest, base: NodeMatcherTest);

impl NodeMatcherTestDiamondMatcherMatchTest {
    pub unsafe fn test_body(&self) {
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        {
            let branch = self.graph().new_node_with_2_nodes(
                self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
                zero,
                self.graph().start(),
            );
            let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
            let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
            let merge = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false);
            rt::local!(matcher = DiamondMatcher::construct(merge));
            expect_true!(
                matcher.matched(),
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                c"matcher.Matched()",
                2116
            );
            expect_eq_4!(
                branch.p(),
                Ptr::to(&mut matcher.branch()),
                c"branch",
                c"matcher.Branch()",
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                2117
            );
            expect_eq_4!(
                if_true.p(),
                Ptr::to(&mut matcher.if_true()),
                c"if_true",
                c"matcher.IfTrue()",
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                2118
            );
            expect_eq_4!(
                if_false.p(),
                Ptr::to(&mut matcher.if_false()),
                c"if_false",
                c"matcher.IfFalse()",
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                2119
            );
            expect_eq_5!(
                merge.p(),
                Ptr::to(&mut matcher.merge()),
                c"merge",
                c"matcher.Merge()",
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                2120
            );
        }
        {
            let branch = self.graph().new_node_with_2_nodes(
                self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
                zero,
                self.graph().start(),
            );
            let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
            let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
            let merge = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false);
            rt::local!(matcher = DiamondMatcher::construct(merge));
            expect_true!(
                matcher.matched(),
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                c"matcher.Matched()",
                2129
            );
            expect_eq_4!(
                branch.p(),
                Ptr::to(&mut matcher.branch()),
                c"branch",
                c"matcher.Branch()",
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                2130
            );
            expect_eq_4!(
                if_true.p(),
                Ptr::to(&mut matcher.if_true()),
                c"if_true",
                c"matcher.IfTrue()",
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                2131
            );
            expect_eq_4!(
                if_false.p(),
                Ptr::to(&mut matcher.if_false()),
                c"if_false",
                c"matcher.IfFalse()",
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                2132
            );
            expect_eq_5!(
                merge.p(),
                Ptr::to(&mut matcher.merge()),
                c"merge",
                c"matcher.Merge()",
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                2133
            );
        }
        let branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            zero,
            self.graph().start(),
        );
        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
        let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
        let merge = self.graph().new_node_with_2_nodes(self.common().merge(2), if_false, if_true);
        rt::local!(matcher = DiamondMatcher::construct(merge));
        expect_true!(
            matcher.matched(),
            c"../../test/unittests/compiler/node-matchers-unittest.cc",
            c"matcher.Matched()",
            2142
        );
        expect_eq_4!(
            branch.p(),
            Ptr::to(&mut matcher.branch()),
            c"branch",
            c"matcher.Branch()",
            c"../../test/unittests/compiler/node-matchers-unittest.cc",
            2143
        );
        expect_eq_4!(
            if_true.p(),
            Ptr::to(&mut matcher.if_true()),
            c"if_true",
            c"matcher.IfTrue()",
            c"../../test/unittests/compiler/node-matchers-unittest.cc",
            2144
        );
        expect_eq_4!(
            if_false.p(),
            Ptr::to(&mut matcher.if_false()),
            c"if_false",
            c"matcher.IfFalse()",
            c"../../test/unittests/compiler/node-matchers-unittest.cc",
            2145
        );
        expect_eq_5!(
            merge.p(),
            Ptr::to(&mut matcher.merge()),
            c"merge",
            c"matcher.Merge()",
            c"../../test/unittests/compiler/node-matchers-unittest.cc",
            2146
        );
    }
}

pub static NODE_MATCHER_TEST_DIAMOND_MATCHER_MATCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_matcher_test_diamond_matcher_match_test_test_info() {
    *NODE_MATCHER_TEST_DIAMOND_MATCHER_MATCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NodeMatcherTest".p(), rt::zeroed!(allocator<i8>))).0), c"DiamondMatcher_match".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/node-matchers-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2107)).0), get_type_id_node_matcher_test(), SuiteApiResolver::<NodeMatcherTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-matchers-unittest.cc".p(), 2107), SuiteApiResolver::<NodeMatcherTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-matchers-unittest.cc".p(), 2107), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNodeMatcherTestDiamondMatcherMatchTest>(TestFactoryImpl::<NodeMatcherTestDiamondMatcherMatchTest>::new_node_matcher_test_diamond_matcher_match_test())).0).release().cast())
    };
}

impl NodeMatcherTestDiamondMatcherMatchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeMatcherTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(NODE_MATCHER_TEST_DIAMOND_MATCHER_MATCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeMatcherTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodeMatcherTestDiamondMatcherMatchTestVtable {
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
pub struct NodeMatcherTestDiamondMatcherFailTest {
    pub base: NodeMatcherTest,
}

rt::derives!(NodeMatcherTestDiamondMatcherFailTest, base: NodeMatcherTest);

impl NodeMatcherTestDiamondMatcherFailTest {
    pub unsafe fn test_body(&self) {
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        {
            let branch = self.graph().new_node_with_2_nodes(
                self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
                zero,
                self.graph().start(),
            );
            let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
            let if_value = self.graph().new_node_with_node(self.common().if_value(1, 0, BranchHint::None), branch);
            let merge = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_value);
            rt::local!(matcher = DiamondMatcher::construct(merge));
            expect_false_2!(
                matcher.matched(),
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                c"matcher.Matched()",
                2160
            );
        }
        {
            let branch = self.graph().new_node_with_2_nodes(
                self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
                zero,
                self.graph().start(),
            );
            let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
            let if_value = self.graph().new_node_with_node(self.common().if_value(1, 0, BranchHint::None), branch);
            let merge = self.graph().new_node_with_2_nodes(self.common().merge(2), if_false, if_value);
            rt::local!(matcher = DiamondMatcher::construct(merge));
            expect_false_2!(
                matcher.matched(),
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                c"matcher.Matched()",
                2169
            );
        }
        {
            let branch = self.graph().new_node_with_2_nodes(
                self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
                zero,
                self.graph().start(),
            );
            let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
            let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
            let merge = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false);
            rt::local!(matcher = DiamondMatcher::construct(merge));
            expect_true!(
                matcher.matched(),
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                c"matcher.Matched()",
                2178
            );
            expect_eq_4!(
                branch.p(),
                Ptr::to(&mut matcher.branch()),
                c"branch",
                c"matcher.Branch()",
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                2179
            );
            expect_eq_4!(
                if_true.p(),
                Ptr::to(&mut matcher.if_true()),
                c"if_true",
                c"matcher.IfTrue()",
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                2180
            );
            expect_eq_4!(
                if_false.p(),
                Ptr::to(&mut matcher.if_false()),
                c"if_false",
                c"matcher.IfFalse()",
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                2181
            );
            expect_eq_4!(
                merge.p(),
                Ptr::to(&mut matcher.merge()),
                c"merge",
                c"matcher.Merge()",
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                2182
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        let t = rt::room!(DiamondMatcher);
                        t.construct(branch);
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(t.matched()),
                            expected_result: false,
                        }
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"DiamondMatcher(branch).Matched()".p(),
                            c"true".p(),
                            c"false".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            2184,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        let t = rt::room!(DiamondMatcher);
                        t.construct(if_true);
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(t.matched()),
                            expected_result: false,
                        }
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"DiamondMatcher(if_true).Matched()".p(),
                            c"true".p(),
                            c"false".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            2185,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    let t = rt::room!(DiamondMatcher);
                    t.construct(if_false);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(t.matched()),
                        expected_result: false,
                    }
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/compiler/node-matchers-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"DiamondMatcher(if_false).Matched()".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        2186,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            let branch = self.graph().new_node_with_2_nodes(
                self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
                zero,
                self.graph().start(),
            );
            let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
            let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
            let merge =
                self.graph().new_node_with_3_nodes(self.common().merge(3), if_true, if_false, self.graph().start());
            rt::local!(matcher = DiamondMatcher::construct(merge));
            expect_false_2!(
                matcher.matched(),
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                c"matcher.Matched()",
                2196
            );
        }
        {
            let branch = self.graph().new_node_with_2_nodes(
                self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
                zero,
                self.graph().start(),
            );
            let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
            let if_false = self.graph().start();
            let merge = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false);
            rt::local!(matcher = DiamondMatcher::construct(merge));
            expect_false_2!(
                matcher.matched(),
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                c"matcher.Matched()",
                2205
            );
        }
        {
            let branch = self.graph().new_node_with_2_nodes(
                self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
                zero,
                self.graph().start(),
            );
            let if_true = self.graph().start();
            let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
            let merge = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false);
            rt::local!(matcher = DiamondMatcher::construct(merge));
            expect_false_2!(
                matcher.matched(),
                c"../../test/unittests/compiler/node-matchers-unittest.cc",
                c"matcher.Matched()",
                2214
            );
        }
        let branch1 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            zero,
            self.graph().start(),
        );
        let branch2 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            zero,
            self.graph().start(),
        );
        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch1);
        let if_false = self.graph().new_node_with_node(self.common().if_false(), branch2);
        let merge = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false);
        rt::local!(matcher = DiamondMatcher::construct(merge));
        expect_false_2!(
            matcher.matched(),
            c"../../test/unittests/compiler/node-matchers-unittest.cc",
            c"matcher.Matched()",
            2226
        );
    }
}

pub static NODE_MATCHER_TEST_DIAMOND_MATCHER_FAIL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_matcher_test_diamond_matcher_fail_test_test_info() {
    *NODE_MATCHER_TEST_DIAMOND_MATCHER_FAIL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NodeMatcherTest".p(), rt::zeroed!(allocator<i8>))).0), c"DiamondMatcher_fail".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/node-matchers-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2151)).0), get_type_id_node_matcher_test(), SuiteApiResolver::<NodeMatcherTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-matchers-unittest.cc".p(), 2151), SuiteApiResolver::<NodeMatcherTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-matchers-unittest.cc".p(), 2151), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNodeMatcherTestDiamondMatcherFailTest>(TestFactoryImpl::<NodeMatcherTestDiamondMatcherFailTest>::new_node_matcher_test_diamond_matcher_fail_test())).0).release().cast())
    };
}

impl NodeMatcherTestDiamondMatcherFailTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeMatcherTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(NODE_MATCHER_TEST_DIAMOND_MATCHER_FAIL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeMatcherTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodeMatcherTestDiamondMatcherFailTestVtable {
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
