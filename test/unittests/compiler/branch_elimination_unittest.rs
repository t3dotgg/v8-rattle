// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/branch-elimination-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrBranchEliminationTestBranchAfterDiamondTest, UniquePtrBranchEliminationTestBranchInsideLoopSameTest,
    UniquePtrBranchEliminationTestNestedBranchSameFalseTest, UniquePtrBranchEliminationTestNestedBranchSameTrueTest,
    allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::globals::BranchHint;
use crate::src::compiler::branch_elimination::{BranchElimination, BranchEliminationPhase};
use crate::src::compiler::common_operator::BranchSemantics;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_reducer::GraphReducer;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::{
    is_branch, is_dead, is_int32_constant, is_merge, is_phi, is_return,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_branch_elimination_test;
use crate::test_::unittests::test_utils::TestWithNativeContext;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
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
pub struct BranchEliminationTest {
    pub base: GraphTest,
    pub machine: MachineOperatorBuilder,
}

rt::derives!(BranchEliminationTest, base: GraphTest);

impl BranchEliminationTest {
    #[inline]
    pub unsafe fn destroy(&self) { GraphTest::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        GraphTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BRANCH_ELIMINATION_TEST_VTABLE));
        self.machine.construct(
            self.zone(),
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::NO_FLAGS,
            AlignmentRequirements::full_unaligned_access_support(),
        );
    }

    #[inline]
    pub unsafe fn machine(&self) -> Ptr<MachineOperatorBuilder> { self.machine.p() }

    #[inline]
    pub unsafe fn reduce(&self) {
        rt::local!(javascript = JSOperatorBuilder::construct(self.zone()));
        rt::object!(
            jsgraph = JSGraph::construct(
                TestWithNativeContext::isolate(self),
                self.graph(),
                self.common(),
                javascript,
                Ptr::null(),
                self.machine()
            )
        );
        rt::object!(
            graph_reducer = GraphReducer::construct(
                self.zone(),
                self.graph(),
                self.tick_counter(),
                self.broker(),
                jsgraph.dead(),
                Ptr::null()
            )
        );
        rt::object!(
            branch_condition_elimination =
                BranchElimination::construct(graph_reducer.cast(), jsgraph, self.zone(), BranchEliminationPhase::LATE)
        );
        graph_reducer.add_reducer(branch_condition_elimination.cast());
        graph_reducer.reduce_graph();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationTestVtable {
    pub destroy: unsafe fn(*mut BranchEliminationTest),
    pub delete: unsafe fn(*mut BranchEliminationTest),
    pub set_up: unsafe fn(*mut BranchEliminationTest),
    pub tear_down: unsafe fn(*mut BranchEliminationTest),
    pub test_body: unsafe fn(*mut BranchEliminationTest),
    pub setup: unsafe fn(*mut BranchEliminationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_ELIMINATION_TEST_VTABLE: rt::Const<(rt::VTable<BranchEliminationTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BranchEliminationTestVtable {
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
pub struct BranchEliminationTestNestedBranchSameTrueTest {
    pub base: BranchEliminationTest,
}

rt::derives!(BranchEliminationTestNestedBranchSameTrueTest, base: BranchEliminationTest);

impl BranchEliminationTestNestedBranchSameTrueTest {
    pub unsafe fn test_body(&self) {
        // { return (x ? (x ? 1 : 2) : 3; }
        // should be reduced to
        // { return (x ? 1 : 3; }
        let condition = self.parameter(0);
        let outer_branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            condition,
            self.graph().start(),
        );
        let outer_if_true = self.graph().new_node_with_node(self.common().if_true(), outer_branch);
        let inner_branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            condition,
            outer_if_true,
        );
        let inner_if_true = self.graph().new_node_with_node(self.common().if_true(), inner_branch);
        let inner_if_false = self.graph().new_node_with_node(self.common().if_false(), inner_branch);
        let inner_merge = self.graph().new_node_with_2_nodes(self.common().merge(2), inner_if_true, inner_if_false);
        let inner_phi = self.graph().new_node_with_3_nodes(
            self.common().phi(MachineRepresentation::Word32, 2),
            self.int32_constant(1),
            self.int32_constant(2),
            inner_merge,
        );
        let outer_if_false = self.graph().new_node_with_node(self.common().if_false(), outer_branch);
        let outer_merge = self.graph().new_node_with_2_nodes(self.common().merge(2), inner_merge, outer_if_false);
        let outer_phi = self.graph().new_node_with_3_nodes(
            self.common().phi(MachineRepresentation::Word32, 2),
            inner_phi,
            self.int32_constant(3),
            outer_merge,
        );
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        let ret_ = self.graph().new_node_with_4_nodes(
            self.common().return_(1),
            zero,
            outer_phi,
            self.graph().start(),
            outer_merge,
        );
        self.graph().set_end(self.graph().new_node_with_node(self.common().end(1), ret_));
        self.reduce();
        // Outer branch should not be rewritten, the inner branch should be discarded.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(condition));
                rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(self.graph().start()));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_branch(t, t_3));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_2)
                );
                t_4.call(gtest_ar.p(), c"outer_branch".p(), outer_branch.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/branch-elimination-unittest.cc".p(),
                        75,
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
                t = <Matcher<MachineRepresentation>>::construct_from_value(MachineRepresentation::Word32)
            );
            rt::object!(Matcher<i32>, t_2 = <Matcher<i32>>::construct_from_value(1));
            rt::object!(Matcher<Ptr<Node>>, t_3 = is_int32_constant(t_2));
            rt::object!(Matcher<i32>, t_4 = <Matcher<i32>>::construct_from_value(2));
            rt::object!(Matcher<Ptr<Node>>, t_5 = is_int32_constant(t_4));
            rt::object!(Matcher<Ptr<Node>>, t_6 = <Matcher<Ptr<Node>>>::construct_from_value(outer_if_true));
            rt::object!(Matcher<Ptr<Node>>, t_7 = is_dead());
            rt::object!(Matcher<Ptr<Node>>, t_10 = is_merge(t_6, t_7));
            rt::object!(Matcher<Ptr<Node>>, t_9 = is_phi(t, t_3, t_5, t_10));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_8 = make_predicate_formatter_from_matcher(t_9)
            );
            t_8.call(gtest_ar.p(), c"inner_phi".p(), inner_phi.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/branch-elimination-unittest.cc".p(),
                    78,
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
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BranchEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"NestedBranchSameTrue".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/branch-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 41)).0), get_type_id_branch_elimination_test(), SuiteApiResolver::<BranchEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-elimination-unittest.cc".p(), 41), SuiteApiResolver::<BranchEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-elimination-unittest.cc".p(), 41), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBranchEliminationTestNestedBranchSameTrueTest>(TestFactoryImpl::<BranchEliminationTestNestedBranchSameTrueTest>::new_branch_elimination_test_nested_branch_same_true_test())).0).release().cast())
    };
}

impl BranchEliminationTestNestedBranchSameTrueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BranchEliminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BRANCH_ELIMINATION_TEST_NESTED_BRANCH_SAME_TRUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BranchEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationTestNestedBranchSameTrueTestVtable {
    pub destroy: unsafe fn(*mut BranchEliminationTestNestedBranchSameTrueTest),
    pub delete: unsafe fn(*mut BranchEliminationTestNestedBranchSameTrueTest),
    pub set_up: unsafe fn(*mut BranchEliminationTestNestedBranchSameTrueTest),
    pub tear_down: unsafe fn(*mut BranchEliminationTestNestedBranchSameTrueTest),
    pub test_body: unsafe fn(*mut BranchEliminationTestNestedBranchSameTrueTest),
    pub setup: unsafe fn(*mut BranchEliminationTestNestedBranchSameTrueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_ELIMINATION_TEST_NESTED_BRANCH_SAME_TRUE_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchEliminationTestNestedBranchSameTrueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BranchEliminationTestNestedBranchSameTrueTestVtable {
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
pub struct BranchEliminationTestNestedBranchSameFalseTest {
    pub base: BranchEliminationTest,
}

rt::derives!(BranchEliminationTestNestedBranchSameFalseTest, base: BranchEliminationTest);

impl BranchEliminationTestNestedBranchSameFalseTest {
    pub unsafe fn test_body(&self) {
        // { return (x ? 1 : (x ? 2 : 3); }
        // should be reduced to
        // { return (x ? 1 : 3; }
        let condition = self.parameter(0);
        let outer_branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            condition,
            self.graph().start(),
        );
        let outer_if_true = self.graph().new_node_with_node(self.common().if_true(), outer_branch);
        let outer_if_false = self.graph().new_node_with_node(self.common().if_false(), outer_branch);
        let inner_branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            condition,
            outer_if_false,
        );
        let inner_if_true = self.graph().new_node_with_node(self.common().if_true(), inner_branch);
        let inner_if_false = self.graph().new_node_with_node(self.common().if_false(), inner_branch);
        let inner_merge = self.graph().new_node_with_2_nodes(self.common().merge(2), inner_if_true, inner_if_false);
        let inner_phi = self.graph().new_node_with_3_nodes(
            self.common().phi(MachineRepresentation::Word32, 2),
            self.int32_constant(2),
            self.int32_constant(3),
            inner_merge,
        );
        let outer_merge = self.graph().new_node_with_2_nodes(self.common().merge(2), outer_if_true, inner_merge);
        let outer_phi = self.graph().new_node_with_3_nodes(
            self.common().phi(MachineRepresentation::Word32, 2),
            self.int32_constant(1),
            inner_phi,
            outer_merge,
        );
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        let ret_ = self.graph().new_node_with_4_nodes(
            self.common().return_(1),
            zero,
            outer_phi,
            self.graph().start(),
            outer_merge,
        );
        self.graph().set_end(self.graph().new_node_with_node(self.common().end(1), ret_));
        self.reduce();
        // Outer branch should not be rewritten, the inner branch should be discarded.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(condition));
                rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(self.graph().start()));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_branch(t, t_3));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_2)
                );
                t_4.call(gtest_ar.p(), c"outer_branch".p(), outer_branch.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/branch-elimination-unittest.cc".p(),
                        116,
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
                t = <Matcher<MachineRepresentation>>::construct_from_value(MachineRepresentation::Word32)
            );
            rt::object!(Matcher<i32>, t_2 = <Matcher<i32>>::construct_from_value(2));
            rt::object!(Matcher<Ptr<Node>>, t_3 = is_int32_constant(t_2));
            rt::object!(Matcher<i32>, t_4 = <Matcher<i32>>::construct_from_value(3));
            rt::object!(Matcher<Ptr<Node>>, t_5 = is_int32_constant(t_4));
            rt::object!(Matcher<Ptr<Node>>, t_6 = is_dead());
            rt::object!(Matcher<Ptr<Node>>, t_7 = <Matcher<Ptr<Node>>>::construct_from_value(outer_if_false));
            rt::object!(Matcher<Ptr<Node>>, t_10 = is_merge(t_6, t_7));
            rt::object!(Matcher<Ptr<Node>>, t_9 = is_phi(t, t_3, t_5, t_10));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_8 = make_predicate_formatter_from_matcher(t_9)
            );
            t_8.call(gtest_ar.p(), c"inner_phi".p(), inner_phi.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/branch-elimination-unittest.cc".p(),
                    119,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static BRANCH_ELIMINATION_TEST_NESTED_BRANCH_SAME_FALSE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_branch_elimination_test_nested_branch_same_false_test_test_info() {
    *BRANCH_ELIMINATION_TEST_NESTED_BRANCH_SAME_FALSE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BranchEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"NestedBranchSameFalse".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/branch-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 81)).0), get_type_id_branch_elimination_test(), SuiteApiResolver::<BranchEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-elimination-unittest.cc".p(), 81), SuiteApiResolver::<BranchEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-elimination-unittest.cc".p(), 81), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBranchEliminationTestNestedBranchSameFalseTest>(TestFactoryImpl::<BranchEliminationTestNestedBranchSameFalseTest>::new_branch_elimination_test_nested_branch_same_false_test())).0).release().cast())
    };
}

impl BranchEliminationTestNestedBranchSameFalseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BranchEliminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BRANCH_ELIMINATION_TEST_NESTED_BRANCH_SAME_FALSE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BranchEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationTestNestedBranchSameFalseTestVtable {
    pub destroy: unsafe fn(*mut BranchEliminationTestNestedBranchSameFalseTest),
    pub delete: unsafe fn(*mut BranchEliminationTestNestedBranchSameFalseTest),
    pub set_up: unsafe fn(*mut BranchEliminationTestNestedBranchSameFalseTest),
    pub tear_down: unsafe fn(*mut BranchEliminationTestNestedBranchSameFalseTest),
    pub test_body: unsafe fn(*mut BranchEliminationTestNestedBranchSameFalseTest),
    pub setup: unsafe fn(*mut BranchEliminationTestNestedBranchSameFalseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_ELIMINATION_TEST_NESTED_BRANCH_SAME_FALSE_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchEliminationTestNestedBranchSameFalseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BranchEliminationTestNestedBranchSameFalseTestVtable {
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
pub struct BranchEliminationTestBranchAfterDiamondTest {
    pub base: BranchEliminationTest,
}

rt::derives!(BranchEliminationTestBranchAfterDiamondTest, base: BranchEliminationTest);

impl BranchEliminationTestBranchAfterDiamondTest {
    pub unsafe fn test_body(&self) {
        // { var y = x ? 1 : 2; return y + x ? 3 : 4; }
        // second branch's condition should be replaced with a phi.
        let condition = self.parameter(0);
        let branch1 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            condition,
            self.graph().start(),
        );
        let if_true1 = self.graph().new_node_with_node(self.common().if_true(), branch1);
        let if_false1 = self.graph().new_node_with_node(self.common().if_false(), branch1);
        let merge1 = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true1, if_false1);
        let phi1 = self.graph().new_node_with_3_nodes(
            self.common().phi(MachineRepresentation::Word32, 2),
            self.int32_constant(1),
            self.int32_constant(2),
            merge1,
        );
        // Second branch use the same condition.
        let branch2 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            condition,
            merge1,
        );
        let if_true2 = self.graph().new_node_with_node(self.common().if_true(), branch2);
        let if_false2 = self.graph().new_node_with_node(self.common().if_false(), branch2);
        let merge2 = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true2, if_false2);
        let phi2 = self.graph().new_node_with_3_nodes(
            self.common().phi(MachineRepresentation::Word32, 2),
            self.int32_constant(3),
            self.int32_constant(4),
            merge1,
        );
        let add = self.graph().new_node_with_2_nodes(self.machine().int32_add(), phi1, phi2);
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        let ret_ =
            self.graph().new_node_with_4_nodes(self.common().return_(1), zero, add, self.graph().start(), merge2);
        self.graph().set_end(self.graph().new_node_with_node(self.common().end(1), ret_));
        self.reduce();
        // The branch condition for branch2 should be a phi with constants.
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(
                Matcher<MachineRepresentation>,
                t = <Matcher<MachineRepresentation>>::construct_from_value(MachineRepresentation::Word32)
            );
            rt::object!(Matcher<i32>, t_4 = <Matcher<i32>>::construct_from_value(1));
            rt::object!(Matcher<Ptr<Node>>, t_5 = is_int32_constant(t_4));
            rt::object!(Matcher<i32>, t_6 = <Matcher<i32>>::construct_from_value(0));
            rt::object!(Matcher<Ptr<Node>>, t_7 = is_int32_constant(t_6));
            rt::object!(Matcher<Ptr<Node>>, t_8 = <Matcher<Ptr<Node>>>::construct_from_value(merge1));
            rt::object!(Matcher<Ptr<Node>>, t_3 = is_phi(t, t_5, t_7, t_8));
            rt::object!(Matcher<Ptr<Node>>, t_9 = <Matcher<Ptr<Node>>>::construct_from_value(merge1));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_branch(t_3, t_9));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_10 = make_predicate_formatter_from_matcher(t_2)
            );
            t_10.call(gtest_ar.p(), c"branch2".p(), branch2.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/branch-elimination-unittest.cc".p(),
                    156,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static BRANCH_ELIMINATION_TEST_BRANCH_AFTER_DIAMOND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_branch_elimination_test_branch_after_diamond_test_test_info() {
    *BRANCH_ELIMINATION_TEST_BRANCH_AFTER_DIAMOND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BranchEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"BranchAfterDiamond".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/branch-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 122)).0), get_type_id_branch_elimination_test(), SuiteApiResolver::<BranchEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-elimination-unittest.cc".p(), 122), SuiteApiResolver::<BranchEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-elimination-unittest.cc".p(), 122), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBranchEliminationTestBranchAfterDiamondTest>(TestFactoryImpl::<BranchEliminationTestBranchAfterDiamondTest>::new_branch_elimination_test_branch_after_diamond_test())).0).release().cast())
    };
}

impl BranchEliminationTestBranchAfterDiamondTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BranchEliminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BRANCH_ELIMINATION_TEST_BRANCH_AFTER_DIAMOND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BranchEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationTestBranchAfterDiamondTestVtable {
    pub destroy: unsafe fn(*mut BranchEliminationTestBranchAfterDiamondTest),
    pub delete: unsafe fn(*mut BranchEliminationTestBranchAfterDiamondTest),
    pub set_up: unsafe fn(*mut BranchEliminationTestBranchAfterDiamondTest),
    pub tear_down: unsafe fn(*mut BranchEliminationTestBranchAfterDiamondTest),
    pub test_body: unsafe fn(*mut BranchEliminationTestBranchAfterDiamondTest),
    pub setup: unsafe fn(*mut BranchEliminationTestBranchAfterDiamondTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_ELIMINATION_TEST_BRANCH_AFTER_DIAMOND_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchEliminationTestBranchAfterDiamondTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BranchEliminationTestBranchAfterDiamondTestVtable {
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
pub struct BranchEliminationTestBranchInsideLoopSameTest {
    pub base: BranchEliminationTest,
}

rt::derives!(BranchEliminationTestBranchInsideLoopSameTest, base: BranchEliminationTest);

impl BranchEliminationTestBranchInsideLoopSameTest {
    pub unsafe fn test_body(&self) {
        // if (x) while (x) { return 2; } else { return 1; }
        // should be rewritten to
        // if (x) while (true) { return 2; } else { return 1; }

        let condition = self.parameter(0);
        let outer_branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            condition,
            self.graph().start(),
        );
        let outer_if_true = self.graph().new_node_with_node(self.common().if_true(), outer_branch);
        let loop_ =
            self.graph().new_node_with_node(self.common().loop_(1, Ptr::to(&mut FeedbackSource::new())), outer_if_true);
        let effect = self.graph().new_node_with_2_nodes(self.common().effect_phi(1), self.graph().start(), loop_);
        let inner_branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            condition,
            loop_,
        );
        let inner_if_true = self.graph().new_node_with_node(self.common().if_true(), inner_branch);
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        let ret1 = self.graph().new_node_with_4_nodes(
            self.common().return_(1),
            zero,
            self.int32_constant(2),
            effect,
            inner_if_true,
        );
        let inner_if_false = self.graph().new_node_with_node(self.common().if_false(), inner_branch);
        loop_.append_input(self.zone(), inner_if_false);
        NodeProperties::change_op(loop_, self.common().loop_(2, Ptr::to(&mut FeedbackSource::new())));
        effect.insert_input(self.zone(), 1, effect);
        NodeProperties::change_op(effect, self.common().effect_phi(2));
        let outer_if_false = self.graph().new_node_with_node(self.common().if_false(), outer_branch);
        let outer_merge = self.graph().new_node_with_2_nodes(self.common().merge(2), loop_, outer_if_false);
        let outer_ephi =
            self.graph().new_node_with_3_nodes(self.common().effect_phi(2), effect, self.graph().start(), outer_merge);
        let ret2 = self.graph().new_node_with_4_nodes(
            self.common().return_(1),
            zero,
            self.int32_constant(1),
            outer_ephi,
            outer_merge,
        );
        let terminate = self.graph().new_node_with_2_nodes(self.common().terminate(), effect, loop_);
        self.graph().set_end(self.graph().new_node_with_3_nodes(self.common().end(3), ret1, ret2, terminate));
        self.reduce();
        // Outer branch should not be rewritten, the inner branch should be discarded.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(condition));
                rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(self.graph().start()));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_branch(t, t_3));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_2)
                );
                t_4.call(gtest_ar.p(), c"outer_branch".p(), outer_branch.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/branch-elimination-unittest.cc".p(),
                        202,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<i32>, t = <Matcher<i32>>::construct_from_value(2));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_int32_constant(t));
            rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(effect));
            rt::object!(Matcher<Ptr<Node>>, t_4 = <Matcher<Ptr<Node>>>::construct_from_value(loop_));
            rt::object!(Matcher<Ptr<Node>>, t_5 = is_return(t_2, t_3, t_4));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_6 = make_predicate_formatter_from_matcher(t_5)
            );
            t_6.call(gtest_ar.p(), c"ret1".p(), ret1.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/branch-elimination-unittest.cc".p(),
                    203,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static BRANCH_ELIMINATION_TEST_BRANCH_INSIDE_LOOP_SAME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_branch_elimination_test_branch_inside_loop_same_test_test_info() {
    *BRANCH_ELIMINATION_TEST_BRANCH_INSIDE_LOOP_SAME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BranchEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"BranchInsideLoopSame".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/branch-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 159)).0), get_type_id_branch_elimination_test(), SuiteApiResolver::<BranchEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/branch-elimination-unittest.cc".p(), 159), SuiteApiResolver::<BranchEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/branch-elimination-unittest.cc".p(), 159), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBranchEliminationTestBranchInsideLoopSameTest>(TestFactoryImpl::<BranchEliminationTestBranchInsideLoopSameTest>::new_branch_elimination_test_branch_inside_loop_same_test())).0).release().cast())
    };
}

impl BranchEliminationTestBranchInsideLoopSameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BranchEliminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BRANCH_ELIMINATION_TEST_BRANCH_INSIDE_LOOP_SAME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BranchEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationTestBranchInsideLoopSameTestVtable {
    pub destroy: unsafe fn(*mut BranchEliminationTestBranchInsideLoopSameTest),
    pub delete: unsafe fn(*mut BranchEliminationTestBranchInsideLoopSameTest),
    pub set_up: unsafe fn(*mut BranchEliminationTestBranchInsideLoopSameTest),
    pub tear_down: unsafe fn(*mut BranchEliminationTestBranchInsideLoopSameTest),
    pub test_body: unsafe fn(*mut BranchEliminationTestBranchInsideLoopSameTest),
    pub setup: unsafe fn(*mut BranchEliminationTestBranchInsideLoopSameTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BRANCH_ELIMINATION_TEST_BRANCH_INSIDE_LOOP_SAME_TEST_VTABLE: rt::Const<(
    rt::VTable<BranchEliminationTestBranchInsideLoopSameTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BranchEliminationTestBranchInsideLoopSameTestVtable {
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
