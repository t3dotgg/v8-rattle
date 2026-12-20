// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/dead-code-elimination-unittest.cc

use crate::lib::functional::{__policy_storage, function, function_111};
use crate::lib::memory::{
    UniquePtrDeadCodeEliminationTestBranchWithDeadControlInputTest,
    UniquePtrDeadCodeEliminationTestEffectPhiWithDeadControlInputTest,
    UniquePtrDeadCodeEliminationTestEndWithDeadAndStartTest, UniquePtrDeadCodeEliminationTestEndWithOnlyDeadInputsTest,
    UniquePtrDeadCodeEliminationTestGeneralDeadPropagationTest,
    UniquePtrDeadCodeEliminationTestIfExceptionWithDeadControlInputTest,
    UniquePtrDeadCodeEliminationTestIfFalseWithDeadInputTest,
    UniquePtrDeadCodeEliminationTestIfSuccessWithDeadInputTest,
    UniquePtrDeadCodeEliminationTestIfTrueWithDeadInputTest,
    UniquePtrDeadCodeEliminationTestLoopWithDeadFirstInputTest,
    UniquePtrDeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest,
    UniquePtrDeadCodeEliminationTestLoopWithOnlyDeadInputsTest,
    UniquePtrDeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest,
    UniquePtrDeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest,
    UniquePtrDeadCodeEliminationTestMergeWithOnlyDeadInputsTest,
    UniquePtrDeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest,
    UniquePtrDeadCodeEliminationTestPhiWithDeadControlInputTest,
    UniquePtrDeadCodeEliminationTestTerminateWithDeadControlInputTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{TupleNodePtrMatcher, tuple, tuple_2};
use crate::src::base::flags::Flags;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder};
use crate::src::compiler::dead_code_elimination::DeadCodeElimination;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_reducer::{AdvancedReducerEditor, Reduction};
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::test_::unittests::compiler::graph_reducer_unittest::MockAdvancedReducerEditor;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::{is_dead, is_effect_phi, is_end, is_loop, is_merge, is_phi};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_dead_code_elimination_test;
use crate::test_::unittests::test_utils::{WithInternalIsolateMixinTestWithContext, WithZoneMixin};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MatcherCastImplNodePtrMatcherNode, PredicateFormatterFromMatcher, make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_nice_strict::StrictMock;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{MockSpec, MockSpec_3};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::WithoutMatchers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest {
    pub base: GraphTest,
}

impl DeadCodeEliminationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self, num_parameters: i32) {
        GraphTest::construct(this as *mut GraphTest, num_parameters);
        *(this as *mut *const rt::Table) = &raw const DEAD_CODE_ELIMINATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphTest::destroy(this as *mut GraphTest); }

    #[inline]
    pub unsafe fn reduce_advanced_reducer_editor(
        this: *mut Self,
        editor: *mut AdvancedReducerEditor,
        node: *mut Node,
    ) -> Reduction {
        rt::local!(
            reducer = DeadCodeElimination::construct(
                editor,
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::common(this as *mut GraphTest),
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                )
            )
        );
        DeadCodeElimination::reduce(reducer, node)
    }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        Self::reduce_advanced_reducer_editor(this, editor as *mut AdvancedReducerEditor, node)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTest),
    pub setup: unsafe fn(*mut DeadCodeEliminationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_VTABLE: rt::Const<(rt::VTable<DeadCodeEliminationTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeadCodeEliminationTestVtable {
            destroy: DeadCodeEliminationTest::destroy,
            delete: |p0| unsafe {
                DeadCodeEliminationTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub static MACHINE_REPRESENTATIONS: rt::Const<[MachineRepresentation; 8]> = rt::Const::new([
    MachineRepresentation::Bit,
    MachineRepresentation::Word8,
    MachineRepresentation::Word16,
    MachineRepresentation::Word32,
    MachineRepresentation::Word64,
    MachineRepresentation::Float32,
    MachineRepresentation::Float64,
    MachineRepresentation::Tagged,
]);

pub const MAX_INPUTS: i32 = 16;

pub static OP0: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_op0() {
    Operator::construct(
        OP0.start(),
        0,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"Op0".as_ptr(),
        1,
        1,
        1,
        1,
        1,
        1,
    );
}

// -----------------------------------------------------------------------------
// General dead propagation

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestGeneralDeadPropagationTest {
    pub base: DeadCodeEliminationTest,
}

impl DeadCodeEliminationTestGeneralDeadPropagationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let value = GraphTest::parameter(this as *mut GraphTest, 0);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let dead = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::dead(GraphTest::common(this as *mut GraphTest)),
        );
        let node = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            OP0.p(),
            value,
            effect,
            dead,
        );
        let r = DeadCodeEliminationTest::reduce(this as *mut DeadCodeEliminationTest, node);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        65,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                    is_dead(t.p());
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_2.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        66,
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
        rt::temp!(t_4, UniquePtrDeadCodeEliminationTestGeneralDeadPropagationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GeneralDeadPropagation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    59,
                );
                t_2.live()
            },
            get_type_id_dead_code_elimination_test(),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                59,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                59,
            ),
            UniquePtrDeadCodeEliminationTestGeneralDeadPropagationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeadCodeEliminationTestGeneralDeadPropagationTest>>(TestFactoryImplVtable::<DeadCodeEliminationTestGeneralDeadPropagationTest>::new_dead_code_elimination_test_general_dead_propagation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTestGeneralDeadPropagationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeadCodeEliminationTest::construct(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DEAD_CODE_ELIMINATION_TEST_GENERAL_DEAD_PROPAGATION_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // General dead propagation
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeadCodeEliminationTest::destroy(this as *mut DeadCodeEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestGeneralDeadPropagationTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestGeneralDeadPropagationTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestGeneralDeadPropagationTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestGeneralDeadPropagationTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestGeneralDeadPropagationTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestGeneralDeadPropagationTest),
    pub setup: unsafe fn(*mut DeadCodeEliminationTestGeneralDeadPropagationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_GENERAL_DEAD_PROPAGATION_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestGeneralDeadPropagationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTestGeneralDeadPropagationTestVtable {
        destroy: DeadCodeEliminationTestGeneralDeadPropagationTest::destroy,
        delete: |p0| unsafe {
            DeadCodeEliminationTestGeneralDeadPropagationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeadCodeEliminationTestGeneralDeadPropagationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// Branch

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestBranchWithDeadControlInputTest {
    pub base: DeadCodeEliminationTest,
}

impl DeadCodeEliminationTestBranchWithDeadControlInputTest {
    pub unsafe fn test_body(this: *mut Self) {
        for hint in rt::values_in(TEST_BODY_HINTS.p()) {
            let mut hint_done = false;
            while !hint_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            77,
                            Message::shl_3::<BranchHint>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<5>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"hint\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                hint,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !hint_done {
                        let r = DeadCodeEliminationTest::reduce(
                            this as *mut DeadCodeEliminationTest,
                            TFGraph::new_node_node_operator_node(
                                GraphTest::graph(this as *mut GraphTest),
                                CommonOperatorBuilder::branch(
                                    GraphTest::common(this as *mut GraphTest),
                                    hint,
                                    BranchSemantics::Unspecified,
                                ),
                                GraphTest::parameter(this as *mut GraphTest, 0),
                                TFGraph::new_node_2(
                                    GraphTest::graph(this as *mut GraphTest),
                                    CommonOperatorBuilder::dead(GraphTest::common(this as *mut GraphTest)),
                                ),
                            ),
                        );
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(r.changed()),
                                    expected_result: true
                                }
                            );
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, basic_string<i8>);
                                    rt::temp!(t_3, AssertHelper);
                                    Message::construct(t.p());
                                    let a = t.live() as *const Message;
                                    AssertHelper::construct_string_view(
                                        t_3.p(),
                                        TestPartResultType::FatalFailure,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"../../test/unittests/compiler/dead-code-elimination-unittest.cc"
                                                .as_ptr(),
                                            __size: 63,
                                            _of: std::marker::PhantomData,
                                        },
                                        81,
                                        <basic_string<i8>>::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_2.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"r.Changed()".as_ptr(),
                                                c"false".as_ptr(),
                                                c"true".as_ptr(),
                                            );
                                            t_2.live()
                                        }),
                                    );
                                    AssertHelper::assign(t_3.live(), a);
                                }
                                return;
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            {
                                rt::temp!(t, Matcher<*mut Node>);
                                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                                    is_dead(t.p());
                                    t.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                    *mut Node,
                                    *mut Node,
                                    0,
                                    MatcherCastImplNodePtrMatcherNode,
                                >(
                                    &raw mut gtest_ar, t_2.live(), c"r.replacement()".as_ptr(), &r.replacement()
                                );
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
                                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                                        82,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        hint_done = true;
                    }
                }
            }
        }
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_BRANCH_WITH_DEAD_CONTROL_INPUT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_branch_with_dead_control_input_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_BRANCH_WITH_DEAD_CONTROL_INPUT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeadCodeEliminationTestBranchWithDeadControlInputTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchWithDeadControlInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    74,
                );
                t_2.live()
            },
            get_type_id_dead_code_elimination_test(),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                74,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                74,
            ),
            UniquePtrDeadCodeEliminationTestBranchWithDeadControlInputTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeadCodeEliminationTestBranchWithDeadControlInputTest>>(TestFactoryImplVtable::<DeadCodeEliminationTestBranchWithDeadControlInputTest>::new_dead_code_elimination_test_branch_with_dead_control_input_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_HINTS: rt::Const<[BranchHint; 3]> =
    rt::Const::new([BranchHint::None, BranchHint::True, BranchHint::False]);

impl DeadCodeEliminationTestBranchWithDeadControlInputTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeadCodeEliminationTest::construct(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DEAD_CODE_ELIMINATION_TEST_BRANCH_WITH_DEAD_CONTROL_INPUT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Branch
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeadCodeEliminationTest::destroy(this as *mut DeadCodeEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestBranchWithDeadControlInputTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestBranchWithDeadControlInputTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestBranchWithDeadControlInputTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestBranchWithDeadControlInputTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestBranchWithDeadControlInputTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestBranchWithDeadControlInputTest),
    pub setup:
        unsafe fn(*mut DeadCodeEliminationTestBranchWithDeadControlInputTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_BRANCH_WITH_DEAD_CONTROL_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestBranchWithDeadControlInputTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTestBranchWithDeadControlInputTestVtable {
        destroy: DeadCodeEliminationTestBranchWithDeadControlInputTest::destroy,
        delete: |p0| unsafe {
            DeadCodeEliminationTestBranchWithDeadControlInputTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeadCodeEliminationTestBranchWithDeadControlInputTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// if_true

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestIfTrueWithDeadInputTest {
    pub base: DeadCodeEliminationTest,
}

impl DeadCodeEliminationTestIfTrueWithDeadInputTest {
    pub unsafe fn test_body(this: *mut Self) {
        let r = DeadCodeEliminationTest::reduce(
            this as *mut DeadCodeEliminationTest,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
                TFGraph::new_node_2(
                    GraphTest::graph(this as *mut GraphTest),
                    CommonOperatorBuilder::dead(GraphTest::common(this as *mut GraphTest)),
                ),
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        94,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                    is_dead(t.p());
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_2.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        95,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_IF_TRUE_WITH_DEAD_INPUT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_if_true_with_dead_input_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_IF_TRUE_WITH_DEAD_INPUT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeadCodeEliminationTestIfTrueWithDeadInputTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IfTrueWithDeadInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    91,
                );
                t_2.live()
            },
            get_type_id_dead_code_elimination_test(),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                91,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                91,
            ),
            UniquePtrDeadCodeEliminationTestIfTrueWithDeadInputTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeadCodeEliminationTestIfTrueWithDeadInputTest>>(TestFactoryImplVtable::<DeadCodeEliminationTestIfTrueWithDeadInputTest>::new_dead_code_elimination_test_if_true_with_dead_input_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTestIfTrueWithDeadInputTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeadCodeEliminationTest::construct(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DEAD_CODE_ELIMINATION_TEST_IF_TRUE_WITH_DEAD_INPUT_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // if_true
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeadCodeEliminationTest::destroy(this as *mut DeadCodeEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestIfTrueWithDeadInputTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestIfTrueWithDeadInputTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestIfTrueWithDeadInputTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestIfTrueWithDeadInputTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestIfTrueWithDeadInputTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestIfTrueWithDeadInputTest),
    pub setup: unsafe fn(*mut DeadCodeEliminationTestIfTrueWithDeadInputTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_IF_TRUE_WITH_DEAD_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestIfTrueWithDeadInputTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTestIfTrueWithDeadInputTestVtable {
        destroy: DeadCodeEliminationTestIfTrueWithDeadInputTest::destroy,
        delete: |p0| unsafe {
            DeadCodeEliminationTestIfTrueWithDeadInputTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeadCodeEliminationTestIfTrueWithDeadInputTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// if_false

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestIfFalseWithDeadInputTest {
    pub base: DeadCodeEliminationTest,
}

impl DeadCodeEliminationTestIfFalseWithDeadInputTest {
    pub unsafe fn test_body(this: *mut Self) {
        let r = DeadCodeEliminationTest::reduce(
            this as *mut DeadCodeEliminationTest,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
                TFGraph::new_node_2(
                    GraphTest::graph(this as *mut GraphTest),
                    CommonOperatorBuilder::dead(GraphTest::common(this as *mut GraphTest)),
                ),
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        106,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                    is_dead(t.p());
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_2.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_IF_FALSE_WITH_DEAD_INPUT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_if_false_with_dead_input_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_IF_FALSE_WITH_DEAD_INPUT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeadCodeEliminationTestIfFalseWithDeadInputTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IfFalseWithDeadInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    103,
                );
                t_2.live()
            },
            get_type_id_dead_code_elimination_test(),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                103,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                103,
            ),
            UniquePtrDeadCodeEliminationTestIfFalseWithDeadInputTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeadCodeEliminationTestIfFalseWithDeadInputTest>>(TestFactoryImplVtable::<DeadCodeEliminationTestIfFalseWithDeadInputTest>::new_dead_code_elimination_test_if_false_with_dead_input_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTestIfFalseWithDeadInputTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeadCodeEliminationTest::construct(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DEAD_CODE_ELIMINATION_TEST_IF_FALSE_WITH_DEAD_INPUT_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // if_false
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeadCodeEliminationTest::destroy(this as *mut DeadCodeEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestIfFalseWithDeadInputTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestIfFalseWithDeadInputTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestIfFalseWithDeadInputTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestIfFalseWithDeadInputTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestIfFalseWithDeadInputTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestIfFalseWithDeadInputTest),
    pub setup: unsafe fn(*mut DeadCodeEliminationTestIfFalseWithDeadInputTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_IF_FALSE_WITH_DEAD_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestIfFalseWithDeadInputTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTestIfFalseWithDeadInputTestVtable {
        destroy: DeadCodeEliminationTestIfFalseWithDeadInputTest::destroy,
        delete: |p0| unsafe {
            DeadCodeEliminationTestIfFalseWithDeadInputTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeadCodeEliminationTestIfFalseWithDeadInputTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// if_success

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestIfSuccessWithDeadInputTest {
    pub base: DeadCodeEliminationTest,
}

impl DeadCodeEliminationTestIfSuccessWithDeadInputTest {
    pub unsafe fn test_body(this: *mut Self) {
        let r = DeadCodeEliminationTest::reduce(
            this as *mut DeadCodeEliminationTest,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_success(GraphTest::common(this as *mut GraphTest)),
                TFGraph::new_node_2(
                    GraphTest::graph(this as *mut GraphTest),
                    CommonOperatorBuilder::dead(GraphTest::common(this as *mut GraphTest)),
                ),
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        118,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                    is_dead(t.p());
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_2.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_IF_SUCCESS_WITH_DEAD_INPUT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_if_success_with_dead_input_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_IF_SUCCESS_WITH_DEAD_INPUT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeadCodeEliminationTestIfSuccessWithDeadInputTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IfSuccessWithDeadInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    115,
                );
                t_2.live()
            },
            get_type_id_dead_code_elimination_test(),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                115,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                115,
            ),
            UniquePtrDeadCodeEliminationTestIfSuccessWithDeadInputTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeadCodeEliminationTestIfSuccessWithDeadInputTest>>(TestFactoryImplVtable::<DeadCodeEliminationTestIfSuccessWithDeadInputTest>::new_dead_code_elimination_test_if_success_with_dead_input_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTestIfSuccessWithDeadInputTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeadCodeEliminationTest::construct(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DEAD_CODE_ELIMINATION_TEST_IF_SUCCESS_WITH_DEAD_INPUT_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // if_success
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeadCodeEliminationTest::destroy(this as *mut DeadCodeEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestIfSuccessWithDeadInputTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestIfSuccessWithDeadInputTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestIfSuccessWithDeadInputTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestIfSuccessWithDeadInputTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestIfSuccessWithDeadInputTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestIfSuccessWithDeadInputTest),
    pub setup: unsafe fn(*mut DeadCodeEliminationTestIfSuccessWithDeadInputTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_IF_SUCCESS_WITH_DEAD_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestIfSuccessWithDeadInputTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTestIfSuccessWithDeadInputTestVtable {
        destroy: DeadCodeEliminationTestIfSuccessWithDeadInputTest::destroy,
        delete: |p0| unsafe {
            DeadCodeEliminationTestIfSuccessWithDeadInputTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeadCodeEliminationTestIfSuccessWithDeadInputTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// if_exception

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestIfExceptionWithDeadControlInputTest {
    pub base: DeadCodeEliminationTest,
}

impl DeadCodeEliminationTestIfExceptionWithDeadControlInputTest {
    pub unsafe fn test_body(this: *mut Self) {
        let r = DeadCodeEliminationTest::reduce(
            this as *mut DeadCodeEliminationTest,
            TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_exception(GraphTest::common(this as *mut GraphTest)),
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
                TFGraph::new_node_2(
                    GraphTest::graph(this as *mut GraphTest),
                    CommonOperatorBuilder::dead(GraphTest::common(this as *mut GraphTest)),
                ),
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        131,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                    is_dead(t.p());
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_2.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_IF_EXCEPTION_WITH_DEAD_CONTROL_INPUT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_if_exception_with_dead_control_input_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_IF_EXCEPTION_WITH_DEAD_CONTROL_INPUT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeadCodeEliminationTestIfExceptionWithDeadControlInputTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IfExceptionWithDeadControlInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    127,
                );
                t_2.live()
            },
            get_type_id_dead_code_elimination_test(),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                127,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                127,
            ),
            UniquePtrDeadCodeEliminationTestIfExceptionWithDeadControlInputTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<DeadCodeEliminationTestIfExceptionWithDeadControlInputTest>,
                >(TestFactoryImplVtable::<
                    DeadCodeEliminationTestIfExceptionWithDeadControlInputTest,
                >::new_dead_code_elimination_test_if_exception_with_dead_control_input_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTestIfExceptionWithDeadControlInputTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeadCodeEliminationTest::construct(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DEAD_CODE_ELIMINATION_TEST_IF_EXCEPTION_WITH_DEAD_CONTROL_INPUT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // if_exception
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeadCodeEliminationTest::destroy(this as *mut DeadCodeEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestIfExceptionWithDeadControlInputTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestIfExceptionWithDeadControlInputTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestIfExceptionWithDeadControlInputTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestIfExceptionWithDeadControlInputTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestIfExceptionWithDeadControlInputTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestIfExceptionWithDeadControlInputTest),
    pub setup: unsafe fn(
        *mut DeadCodeEliminationTestIfExceptionWithDeadControlInputTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_IF_EXCEPTION_WITH_DEAD_CONTROL_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestIfExceptionWithDeadControlInputTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTestIfExceptionWithDeadControlInputTestVtable {
        destroy: DeadCodeEliminationTestIfExceptionWithDeadControlInputTest::destroy,
        delete: |p0| unsafe {
            DeadCodeEliminationTestIfExceptionWithDeadControlInputTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeadCodeEliminationTestIfExceptionWithDeadControlInputTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// End

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestEndWithDeadAndStartTest {
    pub base: DeadCodeEliminationTest,
}

impl DeadCodeEliminationTestEndWithDeadAndStartTest {
    pub unsafe fn test_body(this: *mut Self) {
        let dead = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::dead(GraphTest::common(this as *mut GraphTest)),
        );
        let start = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = DeadCodeEliminationTest::reduce(
            this as *mut DeadCodeEliminationTest,
            TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::end(GraphTest::common(this as *mut GraphTest), 2),
                dead,
                start,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        144,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_end(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), start);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_END_WITH_DEAD_AND_START_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_end_with_dead_and_start_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_END_WITH_DEAD_AND_START_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeadCodeEliminationTestEndWithDeadAndStartTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EndWithDeadAndStart".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    140,
                );
                t_2.live()
            },
            get_type_id_dead_code_elimination_test(),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                140,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                140,
            ),
            UniquePtrDeadCodeEliminationTestEndWithDeadAndStartTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeadCodeEliminationTestEndWithDeadAndStartTest>>(TestFactoryImplVtable::<DeadCodeEliminationTestEndWithDeadAndStartTest>::new_dead_code_elimination_test_end_with_dead_and_start_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTestEndWithDeadAndStartTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeadCodeEliminationTest::construct(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DEAD_CODE_ELIMINATION_TEST_END_WITH_DEAD_AND_START_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // End
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeadCodeEliminationTest::destroy(this as *mut DeadCodeEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestEndWithDeadAndStartTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestEndWithDeadAndStartTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestEndWithDeadAndStartTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestEndWithDeadAndStartTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestEndWithDeadAndStartTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestEndWithDeadAndStartTest),
    pub setup: unsafe fn(*mut DeadCodeEliminationTestEndWithDeadAndStartTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_END_WITH_DEAD_AND_START_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestEndWithDeadAndStartTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTestEndWithDeadAndStartTestVtable {
        destroy: DeadCodeEliminationTestEndWithDeadAndStartTest::destroy,
        delete: |p0| unsafe {
            DeadCodeEliminationTestEndWithDeadAndStartTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeadCodeEliminationTestEndWithDeadAndStartTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestEndWithOnlyDeadInputsTest {
    pub base: DeadCodeEliminationTest,
}

impl DeadCodeEliminationTestEndWithOnlyDeadInputsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(inputs, [*mut Node; MAX_INPUTS as usize]);
        let mut input_count_i: i32 = 1;
        while input_count_i <= MAX_INPUTS - 1 {
            let mut input_count_done = false;
            while !input_count_done {
                let input_count = input_count_i;
                while !input_count_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                                151,
                                Message::shl::<i32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<12>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"input_count\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    input_count,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !input_count_done {
                            for i in 0..input_count {
                                *(inputs as *mut *mut Node).offset(i as isize) = TFGraph::new_node_2(
                                    GraphTest::graph(this as *mut GraphTest),
                                    CommonOperatorBuilder::dead(GraphTest::common(this as *mut GraphTest)),
                                );
                            }
                            let r = DeadCodeEliminationTest::reduce(
                                this as *mut DeadCodeEliminationTest,
                                TFGraph::new_node_with_input_count(
                                    GraphTest::graph(this as *mut GraphTest),
                                    CommonOperatorBuilder::end(
                                        GraphTest::common(this as *mut GraphTest),
                                        input_count as usize,
                                    ),
                                    input_count,
                                    inputs as *const *mut Node,
                                    false,
                                ),
                            );
                            {
                                rt::scoped!(
                                    AssertionResultExpectation,
                                    gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::from_bool(r.changed()),
                                        expected_result: true
                                    }
                                );
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t, Message);
                                        rt::temp!(t_2, basic_string<i8>);
                                        rt::temp!(t_3, AssertHelper);
                                        Message::construct(t.p());
                                        let a = t.live() as *const Message;
                                        AssertHelper::construct_string_view(
                                            t_3.p(),
                                            TestPartResultType::FatalFailure,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data:
                                                    c"../../test/unittests/compiler/dead-code-elimination-unittest.cc"
                                                        .as_ptr(),
                                                __size: 63,
                                                _of: std::marker::PhantomData,
                                            },
                                            157,
                                            <basic_string<i8>>::to_string_view({
                                                get_bool_assertion_failure_message(
                                                    t_2.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"r.Changed()".as_ptr(),
                                                    c"false".as_ptr(),
                                                    c"true".as_ptr(),
                                                );
                                                t_2.live()
                                            }),
                                        );
                                        AssertHelper::assign(t_3.live(), a);
                                    }
                                    return;
                                }
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                {
                                    rt::temp!(t, Matcher<*mut Node>);
                                    rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                    make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                                        is_dead(t.p());
                                        t.live()
                                    });
                                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                        *mut Node,
                                        *mut Node,
                                        0,
                                        MatcherCastImplNodePtrMatcherNode,
                                    >(
                                        &raw mut gtest_ar, t_2.live(), c"r.replacement()".as_ptr(), &r.replacement()
                                    );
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
                                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                                            158,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            input_count_done = true;
                        }
                    }
                }
            }
            input_count_i += 1;
        }
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_END_WITH_ONLY_DEAD_INPUTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_end_with_only_dead_inputs_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_END_WITH_ONLY_DEAD_INPUTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeadCodeEliminationTestEndWithOnlyDeadInputsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EndWithOnlyDeadInputs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    149,
                );
                t_2.live()
            },
            get_type_id_dead_code_elimination_test(),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                149,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                149,
            ),
            UniquePtrDeadCodeEliminationTestEndWithOnlyDeadInputsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeadCodeEliminationTestEndWithOnlyDeadInputsTest>>(TestFactoryImplVtable::<DeadCodeEliminationTestEndWithOnlyDeadInputsTest>::new_dead_code_elimination_test_end_with_only_dead_inputs_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTestEndWithOnlyDeadInputsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeadCodeEliminationTest::construct(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DEAD_CODE_ELIMINATION_TEST_END_WITH_ONLY_DEAD_INPUTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeadCodeEliminationTest::destroy(this as *mut DeadCodeEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestEndWithOnlyDeadInputsTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestEndWithOnlyDeadInputsTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestEndWithOnlyDeadInputsTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestEndWithOnlyDeadInputsTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestEndWithOnlyDeadInputsTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestEndWithOnlyDeadInputsTest),
    pub setup: unsafe fn(*mut DeadCodeEliminationTestEndWithOnlyDeadInputsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_END_WITH_ONLY_DEAD_INPUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestEndWithOnlyDeadInputsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTestEndWithOnlyDeadInputsTestVtable {
        destroy: DeadCodeEliminationTestEndWithOnlyDeadInputsTest::destroy,
        delete: |p0| unsafe {
            DeadCodeEliminationTestEndWithOnlyDeadInputsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeadCodeEliminationTestEndWithOnlyDeadInputsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// Merge

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestMergeWithOnlyDeadInputsTest {
    pub base: DeadCodeEliminationTest,
}

impl DeadCodeEliminationTestMergeWithOnlyDeadInputsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(inputs, [*mut Node; (MAX_INPUTS + 1) as usize]);
        let mut input_count_i: i32 = 1;
        while input_count_i <= MAX_INPUTS - 1 {
            let mut input_count_done = false;
            while !input_count_done {
                let input_count = input_count_i;
                while !input_count_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                                169,
                                Message::shl::<i32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<12>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"input_count\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    input_count,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !input_count_done {
                            for i in 0..input_count {
                                *(inputs as *mut *mut Node).offset(i as isize) = TFGraph::new_node_2(
                                    GraphTest::graph(this as *mut GraphTest),
                                    CommonOperatorBuilder::dead(GraphTest::common(this as *mut GraphTest)),
                                );
                            }
                            let r = DeadCodeEliminationTest::reduce(
                                this as *mut DeadCodeEliminationTest,
                                TFGraph::new_node_with_input_count(
                                    GraphTest::graph(this as *mut GraphTest),
                                    CommonOperatorBuilder::merge(
                                        GraphTest::common(this as *mut GraphTest),
                                        input_count,
                                    ),
                                    input_count,
                                    inputs as *const *mut Node,
                                    false,
                                ),
                            );
                            {
                                rt::scoped!(
                                    AssertionResultExpectation,
                                    gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::from_bool(r.changed()),
                                        expected_result: true
                                    }
                                );
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t, Message);
                                        rt::temp!(t_2, basic_string<i8>);
                                        rt::temp!(t_3, AssertHelper);
                                        Message::construct(t.p());
                                        let a = t.live() as *const Message;
                                        AssertHelper::construct_string_view(
                                            t_3.p(),
                                            TestPartResultType::FatalFailure,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data:
                                                    c"../../test/unittests/compiler/dead-code-elimination-unittest.cc"
                                                        .as_ptr(),
                                                __size: 63,
                                                _of: std::marker::PhantomData,
                                            },
                                            175,
                                            <basic_string<i8>>::to_string_view({
                                                get_bool_assertion_failure_message(
                                                    t_2.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"r.Changed()".as_ptr(),
                                                    c"false".as_ptr(),
                                                    c"true".as_ptr(),
                                                );
                                                t_2.live()
                                            }),
                                        );
                                        AssertHelper::assign(t_3.live(), a);
                                    }
                                    return;
                                }
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                {
                                    rt::temp!(t, Matcher<*mut Node>);
                                    rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                    make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                                        is_dead(t.p());
                                        t.live()
                                    });
                                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                        *mut Node,
                                        *mut Node,
                                        0,
                                        MatcherCastImplNodePtrMatcherNode,
                                    >(
                                        &raw mut gtest_ar, t_2.live(), c"r.replacement()".as_ptr(), &r.replacement()
                                    );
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
                                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                                            176,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            input_count_done = true;
                        }
                    }
                }
            }
            input_count_i += 1;
        }
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_MERGE_WITH_ONLY_DEAD_INPUTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_merge_with_only_dead_inputs_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_MERGE_WITH_ONLY_DEAD_INPUTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeadCodeEliminationTestMergeWithOnlyDeadInputsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MergeWithOnlyDeadInputs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    167,
                );
                t_2.live()
            },
            get_type_id_dead_code_elimination_test(),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                167,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                167,
            ),
            UniquePtrDeadCodeEliminationTestMergeWithOnlyDeadInputsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeadCodeEliminationTestMergeWithOnlyDeadInputsTest>>(TestFactoryImplVtable::<DeadCodeEliminationTestMergeWithOnlyDeadInputsTest>::new_dead_code_elimination_test_merge_with_only_dead_inputs_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTestMergeWithOnlyDeadInputsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeadCodeEliminationTest::construct(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DEAD_CODE_ELIMINATION_TEST_MERGE_WITH_ONLY_DEAD_INPUTS_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Merge
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeadCodeEliminationTest::destroy(this as *mut DeadCodeEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestMergeWithOnlyDeadInputsTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestMergeWithOnlyDeadInputsTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestMergeWithOnlyDeadInputsTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestMergeWithOnlyDeadInputsTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestMergeWithOnlyDeadInputsTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestMergeWithOnlyDeadInputsTest),
    pub setup: unsafe fn(*mut DeadCodeEliminationTestMergeWithOnlyDeadInputsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_MERGE_WITH_ONLY_DEAD_INPUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestMergeWithOnlyDeadInputsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTestMergeWithOnlyDeadInputsTestVtable {
        destroy: DeadCodeEliminationTestMergeWithOnlyDeadInputsTest::destroy,
        delete: |p0| unsafe {
            DeadCodeEliminationTestMergeWithOnlyDeadInputsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeadCodeEliminationTestMergeWithOnlyDeadInputsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest {
    pub base: DeadCodeEliminationTest,
}

impl DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest {
    pub unsafe fn test_body(this: *mut Self) {
        let v0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let v1 = GraphTest::parameter(this as *mut GraphTest, 1);
        let c0 = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            OP0.p(),
            v0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let c1 = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::dead(GraphTest::common(this as *mut GraphTest)),
        );
        let e0 = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            OP0.p(),
            v0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            c0,
        );
        let e1 = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            OP0.p(),
            v1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            c1,
        );
        let merge = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
            c0,
            c1,
        );
        let phi = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::phi(GraphTest::common(this as *mut GraphTest), MachineRepresentation::Tagged, 2),
            v0,
            v1,
            merge,
        );
        let ephi = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::effect_phi(GraphTest::common(this as *mut GraphTest), 2),
            e0,
            e1,
            merge,
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_3, MockSpec<TupleNodePtrMatcher>);
            MockAdvancedReducerEditor::gmock_replace(
                t_3.p(),
                editor as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::construct_from_value(t.p(), phi);
                    t.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_value(t_2.p(), v0);
                    t_2.live()
                },
            );
            MockSpec::<TupleNodePtrMatcher>::internal_expected_at::<tuple_2<*mut Node, *mut Node>, function_111>(
                MockSpec::<TupleNodePtrMatcher>::call(
                    t_3.live(),
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                194,
                c"editor".as_ptr(),
                c"Replace(phi, v0)".as_ptr(),
            );
        }
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_3, MockSpec<TupleNodePtrMatcher>);
            MockAdvancedReducerEditor::gmock_replace(
                t_3.p(),
                editor as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::construct_from_value(t.p(), ephi);
                    t.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_value(t_2.p(), e0);
                    t_2.live()
                },
            );
            MockSpec::<TupleNodePtrMatcher>::internal_expected_at::<tuple_2<*mut Node, *mut Node>, function_111>(
                MockSpec::<TupleNodePtrMatcher>::call(
                    t_3.live(),
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                195,
                c"editor".as_ptr(),
                c"Replace(ephi, e0)".as_ptr(),
            );
        }
        let r = DeadCodeEliminationTest::reduce_advanced_reducer_editor(
            this as *mut DeadCodeEliminationTest,
            editor as *mut AdvancedReducerEditor,
            merge,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        197,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"c0".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const c0,
                &r.replacement(),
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
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_MERGE_WITH_ONE_LIVE_AND_ONE_DEAD_INPUT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_merge_with_one_live_and_one_dead_input_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_MERGE_WITH_ONE_LIVE_AND_ONE_DEAD_INPUT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MergeWithOneLiveAndOneDeadInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    181,
                );
                t_2.live()
            },
            get_type_id_dead_code_elimination_test(),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                181,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                181,
            ),
            UniquePtrDeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest>>(TestFactoryImplVtable::<DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest>::new_dead_code_elimination_test_merge_with_one_live_and_one_dead_input_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeadCodeEliminationTest::construct(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DEAD_CODE_ELIMINATION_TEST_MERGE_WITH_ONE_LIVE_AND_ONE_DEAD_INPUT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeadCodeEliminationTest::destroy(this as *mut DeadCodeEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest),
    pub setup: unsafe fn(
        *mut DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_MERGE_WITH_ONE_LIVE_AND_ONE_DEAD_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTestVtable {
        destroy: DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest::destroy,
        delete: |p0| unsafe {
            DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest {
    pub base: DeadCodeEliminationTest,
}

impl DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let v0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let v1 = GraphTest::parameter(this as *mut GraphTest, 1);
        let v2 = GraphTest::parameter(this as *mut GraphTest, 2);
        let v3 = GraphTest::parameter(this as *mut GraphTest, 3);
        let c0 = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            OP0.p(),
            v0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let c1 = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::dead(GraphTest::common(this as *mut GraphTest)),
        );
        let c2 = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::dead(GraphTest::common(this as *mut GraphTest)),
        );
        let c3 = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            OP0.p(),
            v3,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            c0,
        );
        let e0 = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let e1 = TFGraph::new_node_node_node_operator_3(GraphTest::graph(this as *mut GraphTest), OP0.p(), v1, e0, c0);
        let e2 = TFGraph::new_node_node_node_operator_3(GraphTest::graph(this as *mut GraphTest), OP0.p(), v2, e1, c0);
        let e3 = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            OP0.p(),
            v3,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            c3,
        );
        let merge = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 4),
            c0,
            c1,
            c2,
            c3,
        );
        let phi = TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::phi(GraphTest::common(this as *mut GraphTest), MachineRepresentation::Tagged, 4),
            v0,
            v1,
            v2,
            v3,
            merge,
        );
        let ephi = TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::effect_phi(GraphTest::common(this as *mut GraphTest), 4),
            e0,
            e1,
            e2,
            e3,
            merge,
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, MockSpec_3);
            MockAdvancedReducerEditor::gmock_revisit(t_2.p(), editor as *mut MockAdvancedReducerEditor, {
                <Matcher<*mut Node>>::construct_from_value(t.p(), phi);
                t.live()
            });
            MockSpec_3::internal_expected_at::<tuple<*mut Node>, function<*const __policy_storage, *mut Node>>(
                MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                222,
                c"editor".as_ptr(),
                c"Revisit(phi)".as_ptr(),
            );
        }
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, MockSpec_3);
            MockAdvancedReducerEditor::gmock_revisit(t_2.p(), editor as *mut MockAdvancedReducerEditor, {
                <Matcher<*mut Node>>::construct_from_value(t.p(), ephi);
                t.live()
            });
            MockSpec_3::internal_expected_at::<tuple<*mut Node>, function<*const __policy_storage, *mut Node>>(
                MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                223,
                c"editor".as_ptr(),
                c"Revisit(ephi)".as_ptr(),
            );
        }
        let r = DeadCodeEliminationTest::reduce_advanced_reducer_editor(
            this as *mut DeadCodeEliminationTest,
            editor as *mut AdvancedReducerEditor,
            merge,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        225,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_merge(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), c0);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), c3);
                            t_2.live()
                        },
                    );
                    t_3.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_4.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        226,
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
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, Matcher<*mut Node>);
                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_6.p(), {
                    is_phi(
                        t_5.p(),
                        {
                            <Matcher<MachineRepresentation>>::construct_from_value(
                                t.p(),
                                MachineRepresentation::Tagged,
                            );
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), v0);
                            t_2.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), v3);
                            t_3.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_4.p(), r.replacement());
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
                >(&raw mut gtest_ar, t_6.live(), c"phi".as_ptr(), &raw const phi);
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
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        228,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_5.p(), {
                    is_effect_phi(
                        t_4.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), e0);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), e3);
                            t_2.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), r.replacement());
                            t_3.live()
                        },
                    );
                    t_4.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_5.live(), c"ephi".as_ptr(), &raw const ephi);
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
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        229,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_MERGE_WITH_TWO_LIVE_AND_TWO_DEAD_INPUTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_merge_with_two_live_and_two_dead_inputs_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_MERGE_WITH_TWO_LIVE_AND_TWO_DEAD_INPUTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MergeWithTwoLiveAndTwoDeadInputs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    202,
                );
                t_2.live()
            },
            get_type_id_dead_code_elimination_test(),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                202,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                202,
            ),
            UniquePtrDeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest>>(TestFactoryImplVtable::<DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest>::new_dead_code_elimination_test_merge_with_two_live_and_two_dead_inputs_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeadCodeEliminationTest::construct(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DEAD_CODE_ELIMINATION_TEST_MERGE_WITH_TWO_LIVE_AND_TWO_DEAD_INPUTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeadCodeEliminationTest::destroy(this as *mut DeadCodeEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest),
    pub setup: unsafe fn(
        *mut DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_MERGE_WITH_TWO_LIVE_AND_TWO_DEAD_INPUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTestVtable {
        destroy: DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest::destroy,
        delete: |p0| unsafe {
            DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// Loop

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestLoopWithDeadFirstInputTest {
    pub base: DeadCodeEliminationTest,
}

impl DeadCodeEliminationTestLoopWithDeadFirstInputTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(inputs, [*mut Node; (MAX_INPUTS + 1) as usize]);
        let mut input_count_i: i32 = 1;
        while input_count_i <= MAX_INPUTS - 1 {
            let mut input_count_done = false;
            while !input_count_done {
                let input_count = input_count_i;
                while !input_count_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                                239,
                                Message::shl::<i32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<12>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"input_count\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    input_count,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !input_count_done {
                            (*inputs)[0] = TFGraph::new_node_2(
                                GraphTest::graph(this as *mut GraphTest),
                                CommonOperatorBuilder::dead(GraphTest::common(this as *mut GraphTest)),
                            );
                            for i in 1..input_count {
                                *(inputs as *mut *mut Node).offset(i as isize) =
                                    TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                            }
                            let r = DeadCodeEliminationTest::reduce(
                                this as *mut DeadCodeEliminationTest,
                                TFGraph::new_node_with_input_count(
                                    GraphTest::graph(this as *mut GraphTest),
                                    CommonOperatorBuilder::loop_(
                                        GraphTest::common(this as *mut GraphTest),
                                        input_count,
                                        &FeedbackSource::new(),
                                    ),
                                    input_count,
                                    inputs as *const *mut Node,
                                    false,
                                ),
                            );
                            {
                                rt::scoped!(
                                    AssertionResultExpectation,
                                    gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::from_bool(r.changed()),
                                        expected_result: true
                                    }
                                );
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t, Message);
                                        rt::temp!(t_2, basic_string<i8>);
                                        rt::temp!(t_3, AssertHelper);
                                        Message::construct(t.p());
                                        let a = t.live() as *const Message;
                                        AssertHelper::construct_string_view(
                                            t_3.p(),
                                            TestPartResultType::FatalFailure,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data:
                                                    c"../../test/unittests/compiler/dead-code-elimination-unittest.cc"
                                                        .as_ptr(),
                                                __size: 63,
                                                _of: std::marker::PhantomData,
                                            },
                                            246,
                                            <basic_string<i8>>::to_string_view({
                                                get_bool_assertion_failure_message(
                                                    t_2.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"r.Changed()".as_ptr(),
                                                    c"false".as_ptr(),
                                                    c"true".as_ptr(),
                                                );
                                                t_2.live()
                                            }),
                                        );
                                        AssertHelper::assign(t_3.live(), a);
                                    }
                                    return;
                                }
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                {
                                    rt::temp!(t, Matcher<*mut Node>);
                                    rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                    make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                                        is_dead(t.p());
                                        t.live()
                                    });
                                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                        *mut Node,
                                        *mut Node,
                                        0,
                                        MatcherCastImplNodePtrMatcherNode,
                                    >(
                                        &raw mut gtest_ar, t_2.live(), c"r.replacement()".as_ptr(), &r.replacement()
                                    );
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
                                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                                            247,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            input_count_done = true;
                        }
                    }
                }
            }
            input_count_i += 1;
        }
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_DEAD_FIRST_INPUT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_loop_with_dead_first_input_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_DEAD_FIRST_INPUT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeadCodeEliminationTestLoopWithDeadFirstInputTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoopWithDeadFirstInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    237,
                );
                t_2.live()
            },
            get_type_id_dead_code_elimination_test(),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                237,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                237,
            ),
            UniquePtrDeadCodeEliminationTestLoopWithDeadFirstInputTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeadCodeEliminationTestLoopWithDeadFirstInputTest>>(TestFactoryImplVtable::<DeadCodeEliminationTestLoopWithDeadFirstInputTest>::new_dead_code_elimination_test_loop_with_dead_first_input_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTestLoopWithDeadFirstInputTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeadCodeEliminationTest::construct(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_DEAD_FIRST_INPUT_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Loop
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeadCodeEliminationTest::destroy(this as *mut DeadCodeEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestLoopWithDeadFirstInputTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestLoopWithDeadFirstInputTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestLoopWithDeadFirstInputTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestLoopWithDeadFirstInputTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestLoopWithDeadFirstInputTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestLoopWithDeadFirstInputTest),
    pub setup: unsafe fn(*mut DeadCodeEliminationTestLoopWithDeadFirstInputTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_DEAD_FIRST_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestLoopWithDeadFirstInputTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTestLoopWithDeadFirstInputTestVtable {
        destroy: DeadCodeEliminationTestLoopWithDeadFirstInputTest::destroy,
        delete: |p0| unsafe {
            DeadCodeEliminationTestLoopWithDeadFirstInputTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeadCodeEliminationTestLoopWithDeadFirstInputTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestLoopWithOnlyDeadInputsTest {
    pub base: DeadCodeEliminationTest,
}

impl DeadCodeEliminationTestLoopWithOnlyDeadInputsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(inputs, [*mut Node; (MAX_INPUTS + 1) as usize]);
        let mut input_count_i: i32 = 1;
        while input_count_i <= MAX_INPUTS - 1 {
            let mut input_count_done = false;
            while !input_count_done {
                let input_count = input_count_i;
                while !input_count_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                                254,
                                Message::shl::<i32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<12>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"input_count\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    input_count,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !input_count_done {
                            for i in 0..input_count {
                                *(inputs as *mut *mut Node).offset(i as isize) = TFGraph::new_node_2(
                                    GraphTest::graph(this as *mut GraphTest),
                                    CommonOperatorBuilder::dead(GraphTest::common(this as *mut GraphTest)),
                                );
                            }
                            let r = DeadCodeEliminationTest::reduce(
                                this as *mut DeadCodeEliminationTest,
                                TFGraph::new_node_with_input_count(
                                    GraphTest::graph(this as *mut GraphTest),
                                    CommonOperatorBuilder::loop_(
                                        GraphTest::common(this as *mut GraphTest),
                                        input_count,
                                        &FeedbackSource::new(),
                                    ),
                                    input_count,
                                    inputs as *const *mut Node,
                                    false,
                                ),
                            );
                            {
                                rt::scoped!(
                                    AssertionResultExpectation,
                                    gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::from_bool(r.changed()),
                                        expected_result: true
                                    }
                                );
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t, Message);
                                        rt::temp!(t_2, basic_string<i8>);
                                        rt::temp!(t_3, AssertHelper);
                                        Message::construct(t.p());
                                        let a = t.live() as *const Message;
                                        AssertHelper::construct_string_view(
                                            t_3.p(),
                                            TestPartResultType::FatalFailure,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data:
                                                    c"../../test/unittests/compiler/dead-code-elimination-unittest.cc"
                                                        .as_ptr(),
                                                __size: 63,
                                                _of: std::marker::PhantomData,
                                            },
                                            260,
                                            <basic_string<i8>>::to_string_view({
                                                get_bool_assertion_failure_message(
                                                    t_2.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"r.Changed()".as_ptr(),
                                                    c"false".as_ptr(),
                                                    c"true".as_ptr(),
                                                );
                                                t_2.live()
                                            }),
                                        );
                                        AssertHelper::assign(t_3.live(), a);
                                    }
                                    return;
                                }
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                {
                                    rt::temp!(t, Matcher<*mut Node>);
                                    rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                    make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                                        is_dead(t.p());
                                        t.live()
                                    });
                                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                        *mut Node,
                                        *mut Node,
                                        0,
                                        MatcherCastImplNodePtrMatcherNode,
                                    >(
                                        &raw mut gtest_ar, t_2.live(), c"r.replacement()".as_ptr(), &r.replacement()
                                    );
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
                                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                                            261,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            input_count_done = true;
                        }
                    }
                }
            }
            input_count_i += 1;
        }
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_ONLY_DEAD_INPUTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_loop_with_only_dead_inputs_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_ONLY_DEAD_INPUTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeadCodeEliminationTestLoopWithOnlyDeadInputsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoopWithOnlyDeadInputs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    252,
                );
                t_2.live()
            },
            get_type_id_dead_code_elimination_test(),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                252,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                252,
            ),
            UniquePtrDeadCodeEliminationTestLoopWithOnlyDeadInputsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeadCodeEliminationTestLoopWithOnlyDeadInputsTest>>(TestFactoryImplVtable::<DeadCodeEliminationTestLoopWithOnlyDeadInputsTest>::new_dead_code_elimination_test_loop_with_only_dead_inputs_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTestLoopWithOnlyDeadInputsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeadCodeEliminationTest::construct(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_ONLY_DEAD_INPUTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeadCodeEliminationTest::destroy(this as *mut DeadCodeEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestLoopWithOnlyDeadInputsTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestLoopWithOnlyDeadInputsTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestLoopWithOnlyDeadInputsTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestLoopWithOnlyDeadInputsTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestLoopWithOnlyDeadInputsTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestLoopWithOnlyDeadInputsTest),
    pub setup: unsafe fn(*mut DeadCodeEliminationTestLoopWithOnlyDeadInputsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_ONLY_DEAD_INPUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestLoopWithOnlyDeadInputsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTestLoopWithOnlyDeadInputsTestVtable {
        destroy: DeadCodeEliminationTestLoopWithOnlyDeadInputsTest::destroy,
        delete: |p0| unsafe {
            DeadCodeEliminationTestLoopWithOnlyDeadInputsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeadCodeEliminationTestLoopWithOnlyDeadInputsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest {
    pub base: DeadCodeEliminationTest,
}

impl DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest {
    pub unsafe fn test_body(this: *mut Self) {
        let v0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let v1 = GraphTest::parameter(this as *mut GraphTest, 1);
        let c0 = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            OP0.p(),
            v0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let c1 = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::dead(GraphTest::common(this as *mut GraphTest)),
        );
        let e0 = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            OP0.p(),
            v0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            c0,
        );
        let e1 = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            OP0.p(),
            v1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            c1,
        );
        let loop_ = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::loop_(GraphTest::common(this as *mut GraphTest), 2, &FeedbackSource::new()),
            c0,
            c1,
        );
        let phi = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::phi(GraphTest::common(this as *mut GraphTest), MachineRepresentation::Tagged, 2),
            v0,
            v1,
            loop_,
        );
        let ephi = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::effect_phi(GraphTest::common(this as *mut GraphTest), 2),
            e0,
            e1,
            loop_,
        );
        let terminate = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::terminate(GraphTest::common(this as *mut GraphTest)),
            ephi,
            loop_,
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_3, MockSpec<TupleNodePtrMatcher>);
            MockAdvancedReducerEditor::gmock_replace(
                t_3.p(),
                editor as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::construct_from_value(t.p(), phi);
                    t.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_value(t_2.p(), v0);
                    t_2.live()
                },
            );
            MockSpec::<TupleNodePtrMatcher>::internal_expected_at::<tuple_2<*mut Node, *mut Node>, function_111>(
                MockSpec::<TupleNodePtrMatcher>::call(
                    t_3.live(),
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                280,
                c"editor".as_ptr(),
                c"Replace(phi, v0)".as_ptr(),
            );
        }
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_3, MockSpec<TupleNodePtrMatcher>);
            MockAdvancedReducerEditor::gmock_replace(
                t_3.p(),
                editor as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::construct_from_value(t.p(), ephi);
                    t.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_value(t_2.p(), e0);
                    t_2.live()
                },
            );
            MockSpec::<TupleNodePtrMatcher>::internal_expected_at::<tuple_2<*mut Node, *mut Node>, function_111>(
                MockSpec::<TupleNodePtrMatcher>::call(
                    t_3.live(),
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                281,
                c"editor".as_ptr(),
                c"Replace(ephi, e0)".as_ptr(),
            );
        }
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_3, MockSpec<TupleNodePtrMatcher>);
            MockAdvancedReducerEditor::gmock_replace(
                t_3.p(),
                editor as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::construct_from_value(t.p(), terminate);
                    t.live()
                },
                {
                    is_dead(t_2.p());
                    t_2.live()
                },
            );
            MockSpec::<TupleNodePtrMatcher>::internal_expected_at::<tuple_2<*mut Node, *mut Node>, function_111>(
                MockSpec::<TupleNodePtrMatcher>::call(
                    t_3.live(),
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                282,
                c"editor".as_ptr(),
                c"Replace(terminate, IsDead())".as_ptr(),
            );
        }
        let r = DeadCodeEliminationTest::reduce_advanced_reducer_editor(
            this as *mut DeadCodeEliminationTest,
            editor as *mut AdvancedReducerEditor,
            loop_,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        284,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"c0".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const c0,
                &r.replacement(),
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
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        285,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_ONE_LIVE_AND_ONE_DEAD_INPUT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_loop_with_one_live_and_one_dead_input_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_ONE_LIVE_AND_ONE_DEAD_INPUT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoopWithOneLiveAndOneDeadInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    266,
                );
                t_2.live()
            },
            get_type_id_dead_code_elimination_test(),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                266,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                266,
            ),
            UniquePtrDeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest>,
                >(TestFactoryImplVtable::<
                    DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest,
                >::new_dead_code_elimination_test_loop_with_one_live_and_one_dead_input_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeadCodeEliminationTest::construct(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_ONE_LIVE_AND_ONE_DEAD_INPUT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeadCodeEliminationTest::destroy(this as *mut DeadCodeEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest),
    pub setup:
        unsafe fn(*mut DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_ONE_LIVE_AND_ONE_DEAD_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTestVtable {
        destroy: DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest::destroy,
        delete: |p0| unsafe {
            DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest {
    pub base: DeadCodeEliminationTest,
}

impl DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let v0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let v1 = GraphTest::parameter(this as *mut GraphTest, 1);
        let v2 = GraphTest::parameter(this as *mut GraphTest, 2);
        let v3 = GraphTest::parameter(this as *mut GraphTest, 3);
        let c0 = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            OP0.p(),
            v0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let c1 = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::dead(GraphTest::common(this as *mut GraphTest)),
        );
        let c2 = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::dead(GraphTest::common(this as *mut GraphTest)),
        );
        let c3 = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            OP0.p(),
            v3,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            c0,
        );
        let e0 = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let e1 = TFGraph::new_node_node_node_operator_3(GraphTest::graph(this as *mut GraphTest), OP0.p(), v1, e0, c0);
        let e2 = TFGraph::new_node_node_node_operator_3(GraphTest::graph(this as *mut GraphTest), OP0.p(), v2, e1, c0);
        let e3 = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            OP0.p(),
            v3,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            c3,
        );
        let loop_ = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::loop_(GraphTest::common(this as *mut GraphTest), 4, &FeedbackSource::new()),
            c0,
            c1,
            c2,
            c3,
        );
        let phi = TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::phi(GraphTest::common(this as *mut GraphTest), MachineRepresentation::Tagged, 4),
            v0,
            v1,
            v2,
            v3,
            loop_,
        );
        let ephi = TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::effect_phi(GraphTest::common(this as *mut GraphTest), 4),
            e0,
            e1,
            e2,
            e3,
            loop_,
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, MockSpec_3);
            MockAdvancedReducerEditor::gmock_revisit(t_2.p(), editor as *mut MockAdvancedReducerEditor, {
                <Matcher<*mut Node>>::construct_from_value(t.p(), phi);
                t.live()
            });
            MockSpec_3::internal_expected_at::<tuple<*mut Node>, function<*const __policy_storage, *mut Node>>(
                MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                309,
                c"editor".as_ptr(),
                c"Revisit(phi)".as_ptr(),
            );
        }
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, MockSpec_3);
            MockAdvancedReducerEditor::gmock_revisit(t_2.p(), editor as *mut MockAdvancedReducerEditor, {
                <Matcher<*mut Node>>::construct_from_value(t.p(), ephi);
                t.live()
            });
            MockSpec_3::internal_expected_at::<tuple<*mut Node>, function<*const __policy_storage, *mut Node>>(
                MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                310,
                c"editor".as_ptr(),
                c"Revisit(ephi)".as_ptr(),
            );
        }
        let r = DeadCodeEliminationTest::reduce_advanced_reducer_editor(
            this as *mut DeadCodeEliminationTest,
            editor as *mut AdvancedReducerEditor,
            loop_,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        312,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_loop(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), c0);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), c3);
                            t_2.live()
                        },
                    );
                    t_3.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_4.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        313,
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
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, Matcher<*mut Node>);
                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_6.p(), {
                    is_phi(
                        t_5.p(),
                        {
                            <Matcher<MachineRepresentation>>::construct_from_value(
                                t.p(),
                                MachineRepresentation::Tagged,
                            );
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), v0);
                            t_2.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), v3);
                            t_3.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_4.p(), r.replacement());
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
                >(&raw mut gtest_ar, t_6.live(), c"phi".as_ptr(), &raw const phi);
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
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        315,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_5.p(), {
                    is_effect_phi(
                        t_4.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), e0);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), e3);
                            t_2.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), r.replacement());
                            t_3.live()
                        },
                    );
                    t_4.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_5.live(), c"ephi".as_ptr(), &raw const ephi);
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
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        316,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_TWO_LIVE_AND_TWO_DEAD_INPUTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_loop_with_two_live_and_two_dead_inputs_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_TWO_LIVE_AND_TWO_DEAD_INPUTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoopWithTwoLiveAndTwoDeadInputs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    289,
                );
                t_2.live()
            },
            get_type_id_dead_code_elimination_test(),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                289,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                289,
            ),
            UniquePtrDeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest>>(TestFactoryImplVtable::<DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest>::new_dead_code_elimination_test_loop_with_two_live_and_two_dead_inputs_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeadCodeEliminationTest::construct(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_TWO_LIVE_AND_TWO_DEAD_INPUTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeadCodeEliminationTest::destroy(this as *mut DeadCodeEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest),
    pub setup: unsafe fn(
        *mut DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_TWO_LIVE_AND_TWO_DEAD_INPUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTestVtable {
        destroy: DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest::destroy,
        delete: |p0| unsafe {
            DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// Phi

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestPhiWithDeadControlInputTest {
    pub base: DeadCodeEliminationTest,
}

impl DeadCodeEliminationTestPhiWithDeadControlInputTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(inputs, [*mut Node; (MAX_INPUTS + 1) as usize]);
        for rep in rt::values_in(MACHINE_REPRESENTATIONS.p()) {
            let mut rep_done = false;
            while !rep_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            326,
                            Message::shl_3::<MachineRepresentation>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<4>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"rep\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                rep,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !rep_done {
                        let mut input_count_i: i32 = 1;
                        while input_count_i <= MAX_INPUTS {
                            let mut input_count_done = false;
                            while !input_count_done {
                                let input_count = input_count_i;
                                while !input_count_done {
                                    {
                                        rt::local!(gtest_trace_2, ScopedTrace);
                                        {
                                            rt::temp!(t, Message);
                                            ScopedTrace::construct_message(
                                                gtest_trace_2,
                                                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc"
                                                    .as_ptr(),
                                                327,
                                                Message::shl::<i32>(
                                                    Message::shl_i8_array::<4>(
                                                        Message::shl_i8_array::<12>(
                                                            {
                                                                Message::construct(t.p());
                                                                t.live()
                                                            },
                                                            rt::literal(b"input_count\0"),
                                                        ),
                                                        rt::literal(b" = \0"),
                                                    ),
                                                    input_count,
                                                ),
                                            );
                                        }
                                        let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                        while !input_count_done {
                                            for i in 0..input_count {
                                                *(inputs as *mut *mut Node).offset(i as isize) =
                                                    GraphTest::parameter(this as *mut GraphTest, i);
                                            }
                                            *(inputs as *mut *mut Node).offset(input_count as isize) =
                                                TFGraph::new_node_2(
                                                    GraphTest::graph(this as *mut GraphTest),
                                                    CommonOperatorBuilder::dead(GraphTest::common(
                                                        this as *mut GraphTest,
                                                    )),
                                                );
                                            let r = DeadCodeEliminationTest::reduce(
                                                this as *mut DeadCodeEliminationTest,
                                                TFGraph::new_node_with_input_count(
                                                    GraphTest::graph(this as *mut GraphTest),
                                                    CommonOperatorBuilder::phi(
                                                        GraphTest::common(this as *mut GraphTest),
                                                        rep,
                                                        input_count,
                                                    ),
                                                    input_count.wrapping_add(1),
                                                    inputs as *const *mut Node,
                                                    false,
                                                ),
                                            );
                                            {
                                                rt::scoped!(
                                                    AssertionResultExpectation,
                                                    gtest_are_ = AssertionResultExpectation {
                                                        assertion_result: AssertionResult::from_bool(r.changed()),
                                                        expected_result: true
                                                    }
                                                );
                                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                    {
                                                        rt::temp!(t, Message);
                                                        rt::temp!(t_2, basic_string<i8>);
                                                        rt::temp!(t_3, AssertHelper);
                                                        Message::construct(t.p());
                                                        let a = t.live() as *const Message;
                                                        AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(), __size: 63, _of: std::marker::PhantomData }, 334, <basic_string<i8>>::to_string_view({
                                                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                            t_2.live()
                                                        }));
                                                        AssertHelper::assign(t_3.live(), a);
                                                    }
                                                    return;
                                                }
                                            }
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                {
                                                    rt::temp!(t, Matcher<*mut Node>);
                                                    rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                                    make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(
                                                        t_2.p(),
                                                        {
                                                            is_dead(t.p());
                                                            t.live()
                                                        },
                                                    );
                                                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                        *mut Node,
                                                        *mut Node,
                                                        0,
                                                        MatcherCastImplNodePtrMatcherNode,
                                                    >(
                                                        &raw mut gtest_ar,
                                                        t_2.live(),
                                                        c"r.replacement()".as_ptr(),
                                                        &r.replacement(),
                                                    );
                                                }
                                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                    {
                                                        rt::temp!(t, Message);
                                                        rt::temp!(t_2, AssertHelper);
                                                        Message::construct(t.p());
                                                        let a = t.live() as *const Message;
                                                        AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(), 335, AssertionResult::failure_message(&raw const gtest_ar));
                                                        AssertHelper::assign(t_2.live(), a);
                                                    }
                                                }
                                            }
                                            input_count_done = true;
                                        }
                                    }
                                }
                            }
                            input_count_i += 1;
                        }
                        rep_done = true;
                    }
                }
            }
        }
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_PHI_WITH_DEAD_CONTROL_INPUT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_phi_with_dead_control_input_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_PHI_WITH_DEAD_CONTROL_INPUT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeadCodeEliminationTestPhiWithDeadControlInputTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PhiWithDeadControlInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    324,
                );
                t_2.live()
            },
            get_type_id_dead_code_elimination_test(),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                324,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                324,
            ),
            UniquePtrDeadCodeEliminationTestPhiWithDeadControlInputTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeadCodeEliminationTestPhiWithDeadControlInputTest>>(TestFactoryImplVtable::<DeadCodeEliminationTestPhiWithDeadControlInputTest>::new_dead_code_elimination_test_phi_with_dead_control_input_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTestPhiWithDeadControlInputTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeadCodeEliminationTest::construct(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DEAD_CODE_ELIMINATION_TEST_PHI_WITH_DEAD_CONTROL_INPUT_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Phi
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeadCodeEliminationTest::destroy(this as *mut DeadCodeEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestPhiWithDeadControlInputTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestPhiWithDeadControlInputTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestPhiWithDeadControlInputTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestPhiWithDeadControlInputTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestPhiWithDeadControlInputTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestPhiWithDeadControlInputTest),
    pub setup: unsafe fn(*mut DeadCodeEliminationTestPhiWithDeadControlInputTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_PHI_WITH_DEAD_CONTROL_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestPhiWithDeadControlInputTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTestPhiWithDeadControlInputTestVtable {
        destroy: DeadCodeEliminationTestPhiWithDeadControlInputTest::destroy,
        delete: |p0| unsafe {
            DeadCodeEliminationTestPhiWithDeadControlInputTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeadCodeEliminationTestPhiWithDeadControlInputTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// effect_phi

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestEffectPhiWithDeadControlInputTest {
    pub base: DeadCodeEliminationTest,
}

impl DeadCodeEliminationTestEffectPhiWithDeadControlInputTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(inputs, [*mut Node; (MAX_INPUTS + 1) as usize]);
        let mut input_count_i: i32 = 1;
        while input_count_i <= MAX_INPUTS {
            let mut input_count_done = false;
            while !input_count_done {
                let input_count = input_count_i;
                while !input_count_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                                347,
                                Message::shl::<i32>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<12>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"input_count\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    input_count,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !input_count_done {
                            for i in 0..input_count {
                                *(inputs as *mut *mut Node).offset(i as isize) =
                                    TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                            }
                            *(inputs as *mut *mut Node).offset(input_count as isize) = TFGraph::new_node_2(
                                GraphTest::graph(this as *mut GraphTest),
                                CommonOperatorBuilder::dead(GraphTest::common(this as *mut GraphTest)),
                            );
                            let r = DeadCodeEliminationTest::reduce(
                                this as *mut DeadCodeEliminationTest,
                                TFGraph::new_node_with_input_count(
                                    GraphTest::graph(this as *mut GraphTest),
                                    CommonOperatorBuilder::effect_phi(
                                        GraphTest::common(this as *mut GraphTest),
                                        input_count,
                                    ),
                                    input_count.wrapping_add(1),
                                    inputs as *const *mut Node,
                                    false,
                                ),
                            );
                            {
                                rt::scoped!(
                                    AssertionResultExpectation,
                                    gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::from_bool(r.changed()),
                                        expected_result: true
                                    }
                                );
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t, Message);
                                        rt::temp!(t_2, basic_string<i8>);
                                        rt::temp!(t_3, AssertHelper);
                                        Message::construct(t.p());
                                        let a = t.live() as *const Message;
                                        AssertHelper::construct_string_view(
                                            t_3.p(),
                                            TestPartResultType::FatalFailure,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data:
                                                    c"../../test/unittests/compiler/dead-code-elimination-unittest.cc"
                                                        .as_ptr(),
                                                __size: 63,
                                                _of: std::marker::PhantomData,
                                            },
                                            354,
                                            <basic_string<i8>>::to_string_view({
                                                get_bool_assertion_failure_message(
                                                    t_2.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"r.Changed()".as_ptr(),
                                                    c"false".as_ptr(),
                                                    c"true".as_ptr(),
                                                );
                                                t_2.live()
                                            }),
                                        );
                                        AssertHelper::assign(t_3.live(), a);
                                    }
                                    return;
                                }
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                {
                                    rt::temp!(t, Matcher<*mut Node>);
                                    rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                    make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                                        is_dead(t.p());
                                        t.live()
                                    });
                                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                        *mut Node,
                                        *mut Node,
                                        0,
                                        MatcherCastImplNodePtrMatcherNode,
                                    >(
                                        &raw mut gtest_ar, t_2.live(), c"r.replacement()".as_ptr(), &r.replacement()
                                    );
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
                                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                                            355,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                            input_count_done = true;
                        }
                    }
                }
            }
            input_count_i += 1;
        }
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_EFFECT_PHI_WITH_DEAD_CONTROL_INPUT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_effect_phi_with_dead_control_input_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_EFFECT_PHI_WITH_DEAD_CONTROL_INPUT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeadCodeEliminationTestEffectPhiWithDeadControlInputTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EffectPhiWithDeadControlInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    345,
                );
                t_2.live()
            },
            get_type_id_dead_code_elimination_test(),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                345,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                345,
            ),
            UniquePtrDeadCodeEliminationTestEffectPhiWithDeadControlInputTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeadCodeEliminationTestEffectPhiWithDeadControlInputTest>>(TestFactoryImplVtable::<DeadCodeEliminationTestEffectPhiWithDeadControlInputTest>::new_dead_code_elimination_test_effect_phi_with_dead_control_input_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTestEffectPhiWithDeadControlInputTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeadCodeEliminationTest::construct(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DEAD_CODE_ELIMINATION_TEST_EFFECT_PHI_WITH_DEAD_CONTROL_INPUT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // effect_phi
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeadCodeEliminationTest::destroy(this as *mut DeadCodeEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestEffectPhiWithDeadControlInputTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestEffectPhiWithDeadControlInputTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestEffectPhiWithDeadControlInputTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestEffectPhiWithDeadControlInputTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestEffectPhiWithDeadControlInputTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestEffectPhiWithDeadControlInputTest),
    pub setup:
        unsafe fn(*mut DeadCodeEliminationTestEffectPhiWithDeadControlInputTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_EFFECT_PHI_WITH_DEAD_CONTROL_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestEffectPhiWithDeadControlInputTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTestEffectPhiWithDeadControlInputTestVtable {
        destroy: DeadCodeEliminationTestEffectPhiWithDeadControlInputTest::destroy,
        delete: |p0| unsafe {
            DeadCodeEliminationTestEffectPhiWithDeadControlInputTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeadCodeEliminationTestEffectPhiWithDeadControlInputTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// Terminate

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestTerminateWithDeadControlInputTest {
    pub base: DeadCodeEliminationTest,
}

impl DeadCodeEliminationTestTerminateWithDeadControlInputTest {
    pub unsafe fn test_body(this: *mut Self) {
        let r = DeadCodeEliminationTest::reduce(
            this as *mut DeadCodeEliminationTest,
            TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::terminate(GraphTest::common(this as *mut GraphTest)),
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
                TFGraph::new_node_2(
                    GraphTest::graph(this as *mut GraphTest),
                    CommonOperatorBuilder::dead(GraphTest::common(this as *mut GraphTest)),
                ),
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r.changed()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        368,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                    is_dead(t.p());
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_2.live(), c"r.replacement()".as_ptr(), &r.replacement());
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
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_TERMINATE_WITH_DEAD_CONTROL_INPUT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_terminate_with_dead_control_input_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_TERMINATE_WITH_DEAD_CONTROL_INPUT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeadCodeEliminationTestTerminateWithDeadControlInputTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateWithDeadControlInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    364,
                );
                t_2.live()
            },
            get_type_id_dead_code_elimination_test(),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                364,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                364,
            ),
            UniquePtrDeadCodeEliminationTestTerminateWithDeadControlInputTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeadCodeEliminationTestTerminateWithDeadControlInputTest>>(TestFactoryImplVtable::<DeadCodeEliminationTestTerminateWithDeadControlInputTest>::new_dead_code_elimination_test_terminate_with_dead_control_input_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTestTerminateWithDeadControlInputTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeadCodeEliminationTest::construct(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DEAD_CODE_ELIMINATION_TEST_TERMINATE_WITH_DEAD_CONTROL_INPUT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Terminate
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeadCodeEliminationTest::destroy(this as *mut DeadCodeEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestTerminateWithDeadControlInputTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestTerminateWithDeadControlInputTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestTerminateWithDeadControlInputTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestTerminateWithDeadControlInputTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestTerminateWithDeadControlInputTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestTerminateWithDeadControlInputTest),
    pub setup:
        unsafe fn(*mut DeadCodeEliminationTestTerminateWithDeadControlInputTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_TERMINATE_WITH_DEAD_CONTROL_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestTerminateWithDeadControlInputTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTestTerminateWithDeadControlInputTestVtable {
        destroy: DeadCodeEliminationTestTerminateWithDeadControlInputTest::destroy,
        delete: |p0| unsafe {
            DeadCodeEliminationTestTerminateWithDeadControlInputTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeadCodeEliminationTestTerminateWithDeadControlInputTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
