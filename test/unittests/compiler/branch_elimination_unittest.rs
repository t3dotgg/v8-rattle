// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/branch-elimination-unittest.cc

use crate::lib::memory::{
    UniquePtrBranchEliminationTestBranchAfterDiamondTest, UniquePtrBranchEliminationTestBranchInsideLoopSameTest,
    UniquePtrBranchEliminationTestNestedBranchSameFalseTest, UniquePtrBranchEliminationTestNestedBranchSameTrueTest,
    allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::globals::BranchHint;
use crate::src::compiler::branch_elimination::{BranchElimination, BranchEliminationPhase};
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_reducer::{AdvancedReducerEditor, GraphReducer, Reducer};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::{
    is_branch, is_dead, is_int32_constant, is_merge, is_phi, is_return,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_branch_elimination_test;
use crate::test_::unittests::test_utils::{WithInternalIsolateMixinTestWithContext, WithZoneMixin};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MatcherCastImplNodePtrMatcherNode, PredicateFormatterFromMatcher, make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationTest {
    pub base: GraphTest,
    pub machine: MachineOperatorBuilder,
}

impl BranchEliminationTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphTest::destroy(this as *mut GraphTest); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTest::construct(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) = &raw const BRANCH_ELIMINATION_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    pub unsafe fn machine(this: *mut Self) -> *mut MachineOperatorBuilder { &raw mut (*this).machine }

    #[inline]
    pub unsafe fn reduce(this: *mut Self) {
        rt::local!(
            javascript = JSOperatorBuilder::construct(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
            ))
        );
        rt::object!(
            jsgraph = JSGraph::construct(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::common(this as *mut GraphTest),
                javascript,
                std::ptr::null_mut::<SimplifiedOperatorBuilder>(),
                Self::machine(this)
            )
        );
        rt::object!(
            graph_reducer = GraphReducer::construct(
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                ),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::tick_counter(this as *mut GraphTest),
                GraphTest::broker(this as *mut GraphTest),
                MachineGraph::dead(jsgraph as *mut MachineGraph),
                std::ptr::null_mut::<ObserveNodeManager>()
            )
        );
        rt::object!(
            branch_condition_elimination = BranchElimination::construct(
                graph_reducer as *mut AdvancedReducerEditor,
                jsgraph,
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                ),
                BranchEliminationPhase::LATE
            )
        );
        GraphReducer::add_reducer(graph_reducer, branch_condition_elimination as *mut Reducer);
        GraphReducer::reduce_graph(graph_reducer);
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
        type_info: std::ptr::null(),
        slots: BranchEliminationTestVtable {
            destroy: BranchEliminationTest::destroy,
            delete: |p0| unsafe {
                BranchEliminationTest::destroy(p0);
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
pub struct BranchEliminationTestNestedBranchSameTrueTest {
    pub base: BranchEliminationTest,
}

impl BranchEliminationTestNestedBranchSameTrueTest {
    pub unsafe fn test_body(this: *mut Self) {
        // { return (x ? (x ? 1 : 2) : 3; }
        // should be reduced to
        // { return (x ? 1 : 3; }
        let condition = GraphTest::parameter(this as *mut GraphTest, 0);
        let outer_branch = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::branch(
                GraphTest::common(this as *mut GraphTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            condition,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let outer_if_true = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
            outer_branch,
        );
        let inner_branch = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::branch(
                GraphTest::common(this as *mut GraphTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            condition,
            outer_if_true,
        );
        let inner_if_true = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
            inner_branch,
        );
        let inner_if_false = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
            inner_branch,
        );
        let inner_merge = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
            inner_if_true,
            inner_if_false,
        );
        let inner_phi = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::phi(GraphTest::common(this as *mut GraphTest), MachineRepresentation::Word32, 2),
            GraphTest::int32_constant(this as *mut GraphTest, 1),
            GraphTest::int32_constant(this as *mut GraphTest, 2),
            inner_merge,
        );
        let outer_if_false = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
            outer_branch,
        );
        let outer_merge = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
            inner_merge,
            outer_if_false,
        );
        let outer_phi = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::phi(GraphTest::common(this as *mut GraphTest), MachineRepresentation::Word32, 2),
            inner_phi,
            GraphTest::int32_constant(this as *mut GraphTest, 3),
            outer_merge,
        );
        let zero = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), 0),
        );
        let ret_ = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::return_(GraphTest::common(this as *mut GraphTest), 1),
            zero,
            outer_phi,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            outer_merge,
        );
        TFGraph::set_end(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::end(GraphTest::common(this as *mut GraphTest), 1),
                ret_,
            ),
        );
        BranchEliminationTest::reduce(this as *mut BranchEliminationTest);
        // Outer branch should not be rewritten, the inner branch should be discarded.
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
                            <Matcher<*mut Node>>::construct_from_value(t.p(), condition);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(
                                t_3.p(),
                                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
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
                >(&raw mut gtest_ar, t_4.live(), c"outer_branch".as_ptr(), &raw const outer_branch);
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
                        c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                        75,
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
                rt::temp!(t_4, Matcher<i32>);
                rt::temp!(t_5, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_10, Matcher<*mut Node>);
                rt::temp!(t_9, Matcher<*mut Node>);
                rt::temp!(t_8, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_8.p(), {
                    is_phi(
                        t_9.p(),
                        {
                            <Matcher<MachineRepresentation>>::construct_from_value(
                                t.p(),
                                MachineRepresentation::Word32,
                            );
                            t.live()
                        },
                        {
                            is_int32_constant(t_3.p(), {
                                <Matcher<i32>>::construct_from_value(t_2.p(), 1);
                                t_2.live()
                            });
                            t_3.live()
                        },
                        {
                            is_int32_constant(t_5.p(), {
                                <Matcher<i32>>::construct_from_value(t_4.p(), 2);
                                t_4.live()
                            });
                            t_5.live()
                        },
                        {
                            is_merge(
                                t_10.p(),
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_6.p(), outer_if_true);
                                    t_6.live()
                                },
                                {
                                    is_dead(t_7.p());
                                    t_7.live()
                                },
                            );
                            t_10.live()
                        },
                    );
                    t_9.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_8.live(), c"inner_phi".as_ptr(), &raw const inner_phi);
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
                        c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                        78,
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
        rt::temp!(t_4, UniquePtrBranchEliminationTestNestedBranchSameTrueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NestedBranchSameTrue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    41,
                );
                t_2.live()
            },
            get_type_id_branch_elimination_test(),
            SuiteApiResolver::<BranchEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<BranchEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                41,
            ),
            UniquePtrBranchEliminationTestNestedBranchSameTrueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchEliminationTestNestedBranchSameTrueTest>>(TestFactoryImplVtable::<BranchEliminationTestNestedBranchSameTrueTest>::new_branch_elimination_test_nested_branch_same_true_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchEliminationTestNestedBranchSameTrueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BranchEliminationTest::construct(this as *mut BranchEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_ELIMINATION_TEST_NESTED_BRANCH_SAME_TRUE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BranchEliminationTest::destroy(this as *mut BranchEliminationTest); }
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
    type_info: std::ptr::null(),
    slots: BranchEliminationTestNestedBranchSameTrueTestVtable {
        destroy: BranchEliminationTestNestedBranchSameTrueTest::destroy,
        delete: |p0| unsafe {
            BranchEliminationTestNestedBranchSameTrueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchEliminationTestNestedBranchSameTrueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationTestNestedBranchSameFalseTest {
    pub base: BranchEliminationTest,
}

impl BranchEliminationTestNestedBranchSameFalseTest {
    pub unsafe fn test_body(this: *mut Self) {
        // { return (x ? 1 : (x ? 2 : 3); }
        // should be reduced to
        // { return (x ? 1 : 3; }
        let condition = GraphTest::parameter(this as *mut GraphTest, 0);
        let outer_branch = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::branch(
                GraphTest::common(this as *mut GraphTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            condition,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let outer_if_true = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
            outer_branch,
        );
        let outer_if_false = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
            outer_branch,
        );
        let inner_branch = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::branch(
                GraphTest::common(this as *mut GraphTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            condition,
            outer_if_false,
        );
        let inner_if_true = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
            inner_branch,
        );
        let inner_if_false = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
            inner_branch,
        );
        let inner_merge = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
            inner_if_true,
            inner_if_false,
        );
        let inner_phi = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::phi(GraphTest::common(this as *mut GraphTest), MachineRepresentation::Word32, 2),
            GraphTest::int32_constant(this as *mut GraphTest, 2),
            GraphTest::int32_constant(this as *mut GraphTest, 3),
            inner_merge,
        );
        let outer_merge = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
            outer_if_true,
            inner_merge,
        );
        let outer_phi = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::phi(GraphTest::common(this as *mut GraphTest), MachineRepresentation::Word32, 2),
            GraphTest::int32_constant(this as *mut GraphTest, 1),
            inner_phi,
            outer_merge,
        );
        let zero = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), 0),
        );
        let ret_ = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::return_(GraphTest::common(this as *mut GraphTest), 1),
            zero,
            outer_phi,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            outer_merge,
        );
        TFGraph::set_end(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::end(GraphTest::common(this as *mut GraphTest), 1),
                ret_,
            ),
        );
        BranchEliminationTest::reduce(this as *mut BranchEliminationTest);
        // Outer branch should not be rewritten, the inner branch should be discarded.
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
                            <Matcher<*mut Node>>::construct_from_value(t.p(), condition);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(
                                t_3.p(),
                                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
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
                >(&raw mut gtest_ar, t_4.live(), c"outer_branch".as_ptr(), &raw const outer_branch);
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
                        c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                        116,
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
                rt::temp!(t_4, Matcher<i32>);
                rt::temp!(t_5, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_10, Matcher<*mut Node>);
                rt::temp!(t_9, Matcher<*mut Node>);
                rt::temp!(t_8, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_8.p(), {
                    is_phi(
                        t_9.p(),
                        {
                            <Matcher<MachineRepresentation>>::construct_from_value(
                                t.p(),
                                MachineRepresentation::Word32,
                            );
                            t.live()
                        },
                        {
                            is_int32_constant(t_3.p(), {
                                <Matcher<i32>>::construct_from_value(t_2.p(), 2);
                                t_2.live()
                            });
                            t_3.live()
                        },
                        {
                            is_int32_constant(t_5.p(), {
                                <Matcher<i32>>::construct_from_value(t_4.p(), 3);
                                t_4.live()
                            });
                            t_5.live()
                        },
                        {
                            is_merge(
                                t_10.p(),
                                {
                                    is_dead(t_6.p());
                                    t_6.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_7.p(), outer_if_false);
                                    t_7.live()
                                },
                            );
                            t_10.live()
                        },
                    );
                    t_9.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_8.live(), c"inner_phi".as_ptr(), &raw const inner_phi);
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
                        c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BRANCH_ELIMINATION_TEST_NESTED_BRANCH_SAME_FALSE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_branch_elimination_test_nested_branch_same_false_test_test_info() {
    *BRANCH_ELIMINATION_TEST_NESTED_BRANCH_SAME_FALSE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchEliminationTestNestedBranchSameFalseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NestedBranchSameFalse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    81,
                );
                t_2.live()
            },
            get_type_id_branch_elimination_test(),
            SuiteApiResolver::<BranchEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver::<BranchEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                81,
            ),
            UniquePtrBranchEliminationTestNestedBranchSameFalseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchEliminationTestNestedBranchSameFalseTest>>(TestFactoryImplVtable::<BranchEliminationTestNestedBranchSameFalseTest>::new_branch_elimination_test_nested_branch_same_false_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchEliminationTestNestedBranchSameFalseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BranchEliminationTest::construct(this as *mut BranchEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_ELIMINATION_TEST_NESTED_BRANCH_SAME_FALSE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BranchEliminationTest::destroy(this as *mut BranchEliminationTest); }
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
    type_info: std::ptr::null(),
    slots: BranchEliminationTestNestedBranchSameFalseTestVtable {
        destroy: BranchEliminationTestNestedBranchSameFalseTest::destroy,
        delete: |p0| unsafe {
            BranchEliminationTestNestedBranchSameFalseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchEliminationTestNestedBranchSameFalseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationTestBranchAfterDiamondTest {
    pub base: BranchEliminationTest,
}

impl BranchEliminationTestBranchAfterDiamondTest {
    pub unsafe fn test_body(this: *mut Self) {
        // { var y = x ? 1 : 2; return y + x ? 3 : 4; }
        // second branch's condition should be replaced with a phi.
        let condition = GraphTest::parameter(this as *mut GraphTest, 0);
        let branch1 = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::branch(
                GraphTest::common(this as *mut GraphTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            condition,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let if_true1 = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
            branch1,
        );
        let if_false1 = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
            branch1,
        );
        let merge1 = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
            if_true1,
            if_false1,
        );
        let phi1 = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::phi(GraphTest::common(this as *mut GraphTest), MachineRepresentation::Word32, 2),
            GraphTest::int32_constant(this as *mut GraphTest, 1),
            GraphTest::int32_constant(this as *mut GraphTest, 2),
            merge1,
        );
        // Second branch use the same condition.
        let branch2 = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::branch(
                GraphTest::common(this as *mut GraphTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            condition,
            merge1,
        );
        let if_true2 = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
            branch2,
        );
        let if_false2 = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
            branch2,
        );
        let merge2 = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
            if_true2,
            if_false2,
        );
        let phi2 = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::phi(GraphTest::common(this as *mut GraphTest), MachineRepresentation::Word32, 2),
            GraphTest::int32_constant(this as *mut GraphTest, 3),
            GraphTest::int32_constant(this as *mut GraphTest, 4),
            merge1,
        );
        let add = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(BranchEliminationTest::machine(this as *mut BranchEliminationTest)),
            phi1,
            phi2,
        );
        let zero = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), 0),
        );
        let ret_ = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::return_(GraphTest::common(this as *mut GraphTest), 1),
            zero,
            add,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            merge2,
        );
        TFGraph::set_end(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::end(GraphTest::common(this as *mut GraphTest), 1),
                ret_,
            ),
        );
        BranchEliminationTest::reduce(this as *mut BranchEliminationTest);
        // The branch condition for branch2 should be a phi with constants.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<MachineRepresentation>);
                rt::temp!(t_4, Matcher<i32>);
                rt::temp!(t_5, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<i32>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_9, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_10, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_10.p(), {
                    is_branch(
                        t_2.p(),
                        {
                            is_phi(
                                t_3.p(),
                                {
                                    <Matcher<MachineRepresentation>>::construct_from_value(
                                        t.p(),
                                        MachineRepresentation::Word32,
                                    );
                                    t.live()
                                },
                                {
                                    is_int32_constant(t_5.p(), {
                                        <Matcher<i32>>::construct_from_value(t_4.p(), 1);
                                        t_4.live()
                                    });
                                    t_5.live()
                                },
                                {
                                    is_int32_constant(t_7.p(), {
                                        <Matcher<i32>>::construct_from_value(t_6.p(), 0);
                                        t_6.live()
                                    });
                                    t_7.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_8.p(), merge1);
                                    t_8.live()
                                },
                            );
                            t_3.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_9.p(), merge1);
                            t_9.live()
                        },
                    );
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_10.live(), c"branch2".as_ptr(), &raw const branch2);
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
                        c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BRANCH_ELIMINATION_TEST_BRANCH_AFTER_DIAMOND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_branch_elimination_test_branch_after_diamond_test_test_info() {
    *BRANCH_ELIMINATION_TEST_BRANCH_AFTER_DIAMOND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchEliminationTestBranchAfterDiamondTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchAfterDiamond".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    122,
                );
                t_2.live()
            },
            get_type_id_branch_elimination_test(),
            SuiteApiResolver::<BranchEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                122,
            ),
            SuiteApiResolver::<BranchEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                122,
            ),
            UniquePtrBranchEliminationTestBranchAfterDiamondTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchEliminationTestBranchAfterDiamondTest>>(TestFactoryImplVtable::<BranchEliminationTestBranchAfterDiamondTest>::new_branch_elimination_test_branch_after_diamond_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchEliminationTestBranchAfterDiamondTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BranchEliminationTest::construct(this as *mut BranchEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_ELIMINATION_TEST_BRANCH_AFTER_DIAMOND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BranchEliminationTest::destroy(this as *mut BranchEliminationTest); }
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
    type_info: std::ptr::null(),
    slots: BranchEliminationTestBranchAfterDiamondTestVtable {
        destroy: BranchEliminationTestBranchAfterDiamondTest::destroy,
        delete: |p0| unsafe {
            BranchEliminationTestBranchAfterDiamondTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchEliminationTestBranchAfterDiamondTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationTestBranchInsideLoopSameTest {
    pub base: BranchEliminationTest,
}

impl BranchEliminationTestBranchInsideLoopSameTest {
    pub unsafe fn test_body(this: *mut Self) {
        // if (x) while (x) { return 2; } else { return 1; }
        // should be rewritten to
        // if (x) while (true) { return 2; } else { return 1; }

        let condition = GraphTest::parameter(this as *mut GraphTest, 0);
        let outer_branch = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::branch(
                GraphTest::common(this as *mut GraphTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            condition,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let outer_if_true = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
            outer_branch,
        );
        let loop_ = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::loop_(GraphTest::common(this as *mut GraphTest), 1, &FeedbackSource::new()),
            outer_if_true,
        );
        let effect = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::effect_phi(GraphTest::common(this as *mut GraphTest), 1),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            loop_,
        );
        let inner_branch = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::branch(
                GraphTest::common(this as *mut GraphTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            condition,
            loop_,
        );
        let inner_if_true = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
            inner_branch,
        );
        let zero = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), 0),
        );
        let ret1 = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::return_(GraphTest::common(this as *mut GraphTest), 1),
            zero,
            GraphTest::int32_constant(this as *mut GraphTest, 2),
            effect,
            inner_if_true,
        );
        let inner_if_false = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
            inner_branch,
        );
        Node::append_input(
            loop_,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            inner_if_false,
        );
        NodeProperties::change_op(
            loop_,
            CommonOperatorBuilder::loop_(GraphTest::common(this as *mut GraphTest), 2, &FeedbackSource::new()),
        );
        Node::insert_input(
            effect,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            1,
            effect,
        );
        NodeProperties::change_op(
            effect,
            CommonOperatorBuilder::effect_phi(GraphTest::common(this as *mut GraphTest), 2),
        );
        let outer_if_false = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
            outer_branch,
        );
        let outer_merge = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
            loop_,
            outer_if_false,
        );
        let outer_ephi = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::effect_phi(GraphTest::common(this as *mut GraphTest), 2),
            effect,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            outer_merge,
        );
        let ret2 = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::return_(GraphTest::common(this as *mut GraphTest), 1),
            zero,
            GraphTest::int32_constant(this as *mut GraphTest, 1),
            outer_ephi,
            outer_merge,
        );
        let terminate = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::terminate(GraphTest::common(this as *mut GraphTest)),
            effect,
            loop_,
        );
        TFGraph::set_end(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::new_node_node_node_operator_3(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::end(GraphTest::common(this as *mut GraphTest), 3),
                ret1,
                ret2,
                terminate,
            ),
        );
        BranchEliminationTest::reduce(this as *mut BranchEliminationTest);
        // Outer branch should not be rewritten, the inner branch should be discarded.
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
                            <Matcher<*mut Node>>::construct_from_value(t.p(), condition);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(
                                t_3.p(),
                                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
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
                >(&raw mut gtest_ar, t_4.live(), c"outer_branch".as_ptr(), &raw const outer_branch);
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
                        c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                        202,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<i32>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, Matcher<*mut Node>);
                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_6.p(), {
                    is_return(
                        t_5.p(),
                        {
                            is_int32_constant(t_2.p(), {
                                <Matcher<i32>>::construct_from_value(t.p(), 2);
                                t.live()
                            });
                            t_2.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), effect);
                            t_3.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_4.p(), loop_);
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
                >(&raw mut gtest_ar, t_6.live(), c"ret1".as_ptr(), &raw const ret1);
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
                        c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                        203,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BRANCH_ELIMINATION_TEST_BRANCH_INSIDE_LOOP_SAME_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_branch_elimination_test_branch_inside_loop_same_test_test_info() {
    *BRANCH_ELIMINATION_TEST_BRANCH_INSIDE_LOOP_SAME_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBranchEliminationTestBranchInsideLoopSameTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BranchEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchInsideLoopSame".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    159,
                );
                t_2.live()
            },
            get_type_id_branch_elimination_test(),
            SuiteApiResolver::<BranchEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                159,
            ),
            SuiteApiResolver::<BranchEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                159,
            ),
            UniquePtrBranchEliminationTestBranchInsideLoopSameTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BranchEliminationTestBranchInsideLoopSameTest>>(TestFactoryImplVtable::<BranchEliminationTestBranchInsideLoopSameTest>::new_branch_elimination_test_branch_inside_loop_same_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchEliminationTestBranchInsideLoopSameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BranchEliminationTest::construct(this as *mut BranchEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const BRANCH_ELIMINATION_TEST_BRANCH_INSIDE_LOOP_SAME_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BranchEliminationTest::destroy(this as *mut BranchEliminationTest); }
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
    type_info: std::ptr::null(),
    slots: BranchEliminationTestBranchInsideLoopSameTestVtable {
        destroy: BranchEliminationTestBranchInsideLoopSameTest::destroy,
        delete: |p0| unsafe {
            BranchEliminationTestBranchInsideLoopSameTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BranchEliminationTestBranchInsideLoopSameTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
