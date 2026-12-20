// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/common-operator-reducer-unittest.cc

use crate::lib::functional::{__policy_storage, function, function_111};
use crate::lib::memory::{
    UniquePtrCommonOperatorReducerTestBranchWithBooleanNotTest,
    UniquePtrCommonOperatorReducerTestBranchWithFalseConstantTest,
    UniquePtrCommonOperatorReducerTestBranchWithInt32OneConstantTest,
    UniquePtrCommonOperatorReducerTestBranchWithInt32ZeroConstantTest,
    UniquePtrCommonOperatorReducerTestBranchWithSelectTest,
    UniquePtrCommonOperatorReducerTestBranchWithTrueConstantTest,
    UniquePtrCommonOperatorReducerTestEffectPhiWithLoopTest, UniquePtrCommonOperatorReducerTestEffectPhiWithMergeTest,
    UniquePtrCommonOperatorReducerTestMergeOfUnusedDiamond0Test,
    UniquePtrCommonOperatorReducerTestMergeOfUnusedDiamond1Test,
    UniquePtrCommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest,
    UniquePtrCommonOperatorReducerTestPhiToFloat32AbsTest, UniquePtrCommonOperatorReducerTestPhiToFloat64AbsTest,
    UniquePtrCommonOperatorReducerTestPhiWithLoopTest, UniquePtrCommonOperatorReducerTestPhiWithMergeTest,
    UniquePtrCommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest,
    UniquePtrCommonOperatorReducerTestSelectToFloat32AbsTest, UniquePtrCommonOperatorReducerTestSelectToFloat64AbsTest,
    UniquePtrCommonOperatorReducerTestSelectWithFalseConstantTest,
    UniquePtrCommonOperatorReducerTestSelectWithInt32OneConstantTest,
    UniquePtrCommonOperatorReducerTestSelectWithInt32ZeroConstantTest,
    UniquePtrCommonOperatorReducerTestSelectWithSameThenAndElseTest,
    UniquePtrCommonOperatorReducerTestSelectWithTrueConstantTest,
    UniquePtrCommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest,
    UniquePtrCommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest,
    UniquePtrCommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{TupleNodePtrMatcher, tuple, tuple_2};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::Flags;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder, branch_hint_of, negate_branch_hint};
use crate::src::compiler::common_operator_reducer::CommonOperatorReducer;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_reducer::{AdvancedReducerEditor, Reduction};
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder, MachineOperatorBuilderFlag};
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::test_::unittests::compiler::graph_reducer_unittest::MockAdvancedReducerEditor;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::{
    is_branch, is_dead, is_end_with_control1_matcher_and_control2_matcher, is_float32_abs, is_float64_abs, is_if_false,
    is_if_true, is_return,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_common_operator_reducer_test;
use crate::test_::unittests::test_utils::{WithInternalIsolateMixinTestWithContext, WithZoneMixin};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MatcherCastImplNodePtrMatcherNode, PredicateFormatterFromMatcher, make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_nice_strict::StrictMock;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    MockSpec, MockSpec_3, TypedExpectation_22,
};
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
pub struct CommonOperatorReducerTest {
    pub base: GraphTest,
    pub machine: MachineOperatorBuilder,
    pub simplified: SimplifiedOperatorBuilder,
}

impl CommonOperatorReducerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self, num_parameters: i32) {
        GraphTest::construct(this as *mut GraphTest, num_parameters);
        *(this as *mut *const rt::Table) = &raw const COMMON_OPERATOR_REDUCER_TEST_VTABLE.0.0.slots as *const rt::Table;
        MachineOperatorBuilder::construct(
            &raw mut (*this).machine,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::NO_FLAGS,
            AlignmentRequirements::full_unaligned_access_support(),
        );
        SimplifiedOperatorBuilder::construct(
            &raw mut (*this).simplified,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphTest::destroy(this as *mut GraphTest); }

    #[inline]
    pub unsafe fn reduce_advanced_reducer_editor(
        this: *mut Self,
        editor: *mut AdvancedReducerEditor,
        node: *mut Node,
        branch_semantics: BranchSemantics,
        flags: EnumSet<MachineOperatorBuilderFlag, usize>,
    ) -> Reduction {
        rt::local!(
            machine = MachineOperatorBuilder::construct(
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                ),
                MachineType::PointerRepresentation(),
                flags,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        rt::local!(
            reducer = CommonOperatorReducer::construct(
                editor,
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::broker(this as *mut GraphTest),
                GraphTest::common(this as *mut GraphTest),
                machine,
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                ),
                branch_semantics
            )
        );
        CommonOperatorReducer::reduce(reducer, node)
    }

    #[inline]
    pub unsafe fn reduce(
        this: *mut Self,
        node: *mut Node,
        branch_semantics: BranchSemantics,
        flags: EnumSet<MachineOperatorBuilderFlag, usize>,
    ) -> Reduction {
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        Self::reduce_advanced_reducer_editor(this, editor as *mut AdvancedReducerEditor, node, branch_semantics, flags)
    }

    #[inline]
    pub unsafe fn machine(this: *mut Self) -> *mut MachineOperatorBuilder { &raw mut (*this).machine }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder { &raw mut (*this).simplified }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTest),
    pub setup: unsafe fn(*mut CommonOperatorReducerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_VTABLE: rt::Const<(rt::VTable<CommonOperatorReducerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CommonOperatorReducerTestVtable {
            destroy: CommonOperatorReducerTest::destroy,
            delete: |p0| unsafe {
                CommonOperatorReducerTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub static BRANCH_HINTS: rt::Const<[BranchHint; 3]> =
    rt::Const::new([BranchHint::None, BranchHint::False, BranchHint::True]);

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

pub static OP0: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_op0() {
    Operator::construct(
        OP0.start(),
        0,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"Op0".as_ptr(),
        0,
        0,
        0,
        1,
        1,
        0,
    );
}

// -----------------------------------------------------------------------------
// Branch

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestBranchWithInt32ZeroConstantTest {
    pub base: CommonOperatorReducerTest,
}

impl CommonOperatorReducerTestBranchWithInt32ZeroConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        for hint in rt::values_in(BRANCH_HINTS.p()) {
            let mut hint_done = false;
            while !hint_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            79,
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
                        {
                            let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                            let branch = TFGraph::new_node_node_operator_node(
                                GraphTest::graph(this as *mut GraphTest),
                                CommonOperatorBuilder::branch(
                                    GraphTest::common(this as *mut GraphTest),
                                    hint,
                                    BranchSemantics::Unspecified,
                                ),
                                GraphTest::int32_constant(this as *mut GraphTest, 0),
                                control,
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
                            rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
                            {
                                rt::temp!(t, Matcher<*mut Node>);
                                rt::temp!(t_3, Matcher<*mut Node>);
                                rt::temp!(t_2, MockSpec<TupleNodePtrMatcher>);
                                MockAdvancedReducerEditor::gmock_replace(
                                    t_2.p(),
                                    editor as *mut MockAdvancedReducerEditor,
                                    {
                                        <Matcher<*mut Node>>::construct_from_value(t.p(), if_true);
                                        t.live()
                                    },
                                    {
                                        is_dead(t_3.p());
                                        t_3.live()
                                    },
                                );
                                MockSpec::<TupleNodePtrMatcher>::internal_expected_at::<
                                    tuple_2<*mut Node, *mut Node>,
                                    function_111,
                                >(
                                    MockSpec::<TupleNodePtrMatcher>::call(
                                        t_2.live(),
                                        WithoutMatchers::get(),
                                        std::ptr::null_mut::<rt::c_void>(),
                                    ),
                                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                    86,
                                    c"editor".as_ptr(),
                                    c"Replace(if_true, IsDead())".as_ptr(),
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
                                        <Matcher<*mut Node>>::construct_from_value(t.p(), if_false);
                                        t.live()
                                    },
                                    {
                                        <Matcher<*mut Node>>::construct_from_value(t_2.p(), control);
                                        t_2.live()
                                    },
                                );
                                MockSpec::<TupleNodePtrMatcher>::internal_expected_at::<
                                    tuple_2<*mut Node, *mut Node>,
                                    function_111,
                                >(
                                    MockSpec::<TupleNodePtrMatcher>::call(
                                        t_3.live(),
                                        WithoutMatchers::get(),
                                        std::ptr::null_mut::<rt::c_void>(),
                                    ),
                                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                    87,
                                    c"editor".as_ptr(),
                                    c"Replace(if_false, control)".as_ptr(),
                                );
                            }
                            let r = CommonOperatorReducerTest::reduce_advanced_reducer_editor(
                                this as *mut CommonOperatorReducerTest,
                                editor as *mut AdvancedReducerEditor,
                                branch,
                                BranchSemantics::Machine,
                                MachineOperatorBuilder::NO_FLAGS,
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
                                                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc"
                                                        .as_ptr(),
                                                __size: 65,
                                                _of: std::marker::PhantomData,
                                            },
                                            89,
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
                                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc"
                                                .as_ptr(),
                                            90,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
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

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorReducerTestBranchWithInt32ZeroConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchWithInt32ZeroConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            get_type_id_common_operator_reducer_test(),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                78,
            ),
            UniquePtrCommonOperatorReducerTestBranchWithInt32ZeroConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorReducerTestBranchWithInt32ZeroConstantTest>>(TestFactoryImplVtable::<CommonOperatorReducerTestBranchWithInt32ZeroConstantTest>::new_common_operator_reducer_test_branch_with_int32_zero_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTestBranchWithInt32ZeroConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorReducerTest::construct(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_INT32_ZERO_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Branch
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonOperatorReducerTest::destroy(this as *mut CommonOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestBranchWithInt32ZeroConstantTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestBranchWithInt32ZeroConstantTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestBranchWithInt32ZeroConstantTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestBranchWithInt32ZeroConstantTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestBranchWithInt32ZeroConstantTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestBranchWithInt32ZeroConstantTest),
    pub setup:
        unsafe fn(*mut CommonOperatorReducerTestBranchWithInt32ZeroConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_INT32_ZERO_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestBranchWithInt32ZeroConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTestBranchWithInt32ZeroConstantTestVtable {
        destroy: CommonOperatorReducerTestBranchWithInt32ZeroConstantTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorReducerTestBranchWithInt32ZeroConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorReducerTestBranchWithInt32ZeroConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestBranchWithInt32OneConstantTest {
    pub base: CommonOperatorReducerTest,
}

impl CommonOperatorReducerTestBranchWithInt32OneConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        for hint in rt::values_in(BRANCH_HINTS.p()) {
            let mut hint_done = false;
            while !hint_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            96,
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
                        {
                            let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                            let branch = TFGraph::new_node_node_operator_node(
                                GraphTest::graph(this as *mut GraphTest),
                                CommonOperatorBuilder::branch(
                                    GraphTest::common(this as *mut GraphTest),
                                    hint,
                                    BranchSemantics::Unspecified,
                                ),
                                GraphTest::int32_constant(this as *mut GraphTest, 1),
                                control,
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
                            rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
                            {
                                rt::temp!(t, Matcher<*mut Node>);
                                rt::temp!(t_3, Matcher<*mut Node>);
                                rt::temp!(t_2, MockSpec<TupleNodePtrMatcher>);
                                MockAdvancedReducerEditor::gmock_replace(
                                    t_2.p(),
                                    editor as *mut MockAdvancedReducerEditor,
                                    {
                                        <Matcher<*mut Node>>::construct_from_value(t.p(), if_true);
                                        t.live()
                                    },
                                    {
                                        <Matcher<*mut Node>>::construct_from_value(t_3.p(), control);
                                        t_3.live()
                                    },
                                );
                                MockSpec::<TupleNodePtrMatcher>::internal_expected_at::<
                                    tuple_2<*mut Node, *mut Node>,
                                    function_111,
                                >(
                                    MockSpec::<TupleNodePtrMatcher>::call(
                                        t_2.live(),
                                        WithoutMatchers::get(),
                                        std::ptr::null_mut::<rt::c_void>(),
                                    ),
                                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                    103,
                                    c"editor".as_ptr(),
                                    c"Replace(if_true, control)".as_ptr(),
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
                                        <Matcher<*mut Node>>::construct_from_value(t.p(), if_false);
                                        t.live()
                                    },
                                    {
                                        is_dead(t_2.p());
                                        t_2.live()
                                    },
                                );
                                MockSpec::<TupleNodePtrMatcher>::internal_expected_at::<
                                    tuple_2<*mut Node, *mut Node>,
                                    function_111,
                                >(
                                    MockSpec::<TupleNodePtrMatcher>::call(
                                        t_3.live(),
                                        WithoutMatchers::get(),
                                        std::ptr::null_mut::<rt::c_void>(),
                                    ),
                                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                    104,
                                    c"editor".as_ptr(),
                                    c"Replace(if_false, IsDead())".as_ptr(),
                                );
                            }
                            let r = CommonOperatorReducerTest::reduce_advanced_reducer_editor(
                                this as *mut CommonOperatorReducerTest,
                                editor as *mut AdvancedReducerEditor,
                                branch,
                                BranchSemantics::Machine,
                                MachineOperatorBuilder::NO_FLAGS,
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
                                                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc"
                                                        .as_ptr(),
                                                __size: 65,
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
                                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc"
                                                .as_ptr(),
                                            107,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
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

pub static COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_INT32_ONE_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_branch_with_int32_one_constant_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_INT32_ONE_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorReducerTestBranchWithInt32OneConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchWithInt32OneConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    95,
                );
                t_2.live()
            },
            get_type_id_common_operator_reducer_test(),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                95,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                95,
            ),
            UniquePtrCommonOperatorReducerTestBranchWithInt32OneConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorReducerTestBranchWithInt32OneConstantTest>>(TestFactoryImplVtable::<CommonOperatorReducerTestBranchWithInt32OneConstantTest>::new_common_operator_reducer_test_branch_with_int32_one_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTestBranchWithInt32OneConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorReducerTest::construct(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_INT32_ONE_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonOperatorReducerTest::destroy(this as *mut CommonOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestBranchWithInt32OneConstantTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestBranchWithInt32OneConstantTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestBranchWithInt32OneConstantTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestBranchWithInt32OneConstantTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestBranchWithInt32OneConstantTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestBranchWithInt32OneConstantTest),
    pub setup:
        unsafe fn(*mut CommonOperatorReducerTestBranchWithInt32OneConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_INT32_ONE_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestBranchWithInt32OneConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTestBranchWithInt32OneConstantTestVtable {
        destroy: CommonOperatorReducerTestBranchWithInt32OneConstantTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorReducerTestBranchWithInt32OneConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorReducerTestBranchWithInt32OneConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestBranchWithFalseConstantTest {
    pub base: CommonOperatorReducerTest,
}

impl CommonOperatorReducerTestBranchWithFalseConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        for hint in rt::values_in(BRANCH_HINTS.p()) {
            let mut hint_done = false;
            while !hint_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            113,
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
                        {
                            let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                            let branch = TFGraph::new_node_node_operator_node(
                                GraphTest::graph(this as *mut GraphTest),
                                CommonOperatorBuilder::branch(
                                    GraphTest::common(this as *mut GraphTest),
                                    hint,
                                    BranchSemantics::Unspecified,
                                ),
                                GraphTest::false_constant(this as *mut GraphTest),
                                control,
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
                            rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
                            {
                                rt::temp!(t, Matcher<*mut Node>);
                                rt::temp!(t_3, Matcher<*mut Node>);
                                rt::temp!(t_2, MockSpec<TupleNodePtrMatcher>);
                                MockAdvancedReducerEditor::gmock_replace(
                                    t_2.p(),
                                    editor as *mut MockAdvancedReducerEditor,
                                    {
                                        <Matcher<*mut Node>>::construct_from_value(t.p(), if_true);
                                        t.live()
                                    },
                                    {
                                        is_dead(t_3.p());
                                        t_3.live()
                                    },
                                );
                                MockSpec::<TupleNodePtrMatcher>::internal_expected_at::<
                                    tuple_2<*mut Node, *mut Node>,
                                    function_111,
                                >(
                                    MockSpec::<TupleNodePtrMatcher>::call(
                                        t_2.live(),
                                        WithoutMatchers::get(),
                                        std::ptr::null_mut::<rt::c_void>(),
                                    ),
                                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                    120,
                                    c"editor".as_ptr(),
                                    c"Replace(if_true, IsDead())".as_ptr(),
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
                                        <Matcher<*mut Node>>::construct_from_value(t.p(), if_false);
                                        t.live()
                                    },
                                    {
                                        <Matcher<*mut Node>>::construct_from_value(t_2.p(), control);
                                        t_2.live()
                                    },
                                );
                                MockSpec::<TupleNodePtrMatcher>::internal_expected_at::<
                                    tuple_2<*mut Node, *mut Node>,
                                    function_111,
                                >(
                                    MockSpec::<TupleNodePtrMatcher>::call(
                                        t_3.live(),
                                        WithoutMatchers::get(),
                                        std::ptr::null_mut::<rt::c_void>(),
                                    ),
                                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                    121,
                                    c"editor".as_ptr(),
                                    c"Replace(if_false, control)".as_ptr(),
                                );
                            }
                            let r = CommonOperatorReducerTest::reduce_advanced_reducer_editor(
                                this as *mut CommonOperatorReducerTest,
                                editor as *mut AdvancedReducerEditor,
                                branch,
                                BranchSemantics::JS,
                                MachineOperatorBuilder::NO_FLAGS,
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
                                                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc"
                                                        .as_ptr(),
                                                __size: 65,
                                                _of: std::marker::PhantomData,
                                            },
                                            123,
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
                                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc"
                                                .as_ptr(),
                                            124,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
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

pub static COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_FALSE_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_branch_with_false_constant_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_FALSE_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorReducerTestBranchWithFalseConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchWithFalseConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    112,
                );
                t_2.live()
            },
            get_type_id_common_operator_reducer_test(),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                112,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                112,
            ),
            UniquePtrCommonOperatorReducerTestBranchWithFalseConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorReducerTestBranchWithFalseConstantTest>>(TestFactoryImplVtable::<CommonOperatorReducerTestBranchWithFalseConstantTest>::new_common_operator_reducer_test_branch_with_false_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTestBranchWithFalseConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorReducerTest::construct(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_FALSE_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonOperatorReducerTest::destroy(this as *mut CommonOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestBranchWithFalseConstantTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestBranchWithFalseConstantTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestBranchWithFalseConstantTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestBranchWithFalseConstantTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestBranchWithFalseConstantTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestBranchWithFalseConstantTest),
    pub setup:
        unsafe fn(*mut CommonOperatorReducerTestBranchWithFalseConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_FALSE_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestBranchWithFalseConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTestBranchWithFalseConstantTestVtable {
        destroy: CommonOperatorReducerTestBranchWithFalseConstantTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorReducerTestBranchWithFalseConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorReducerTestBranchWithFalseConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestBranchWithTrueConstantTest {
    pub base: CommonOperatorReducerTest,
}

impl CommonOperatorReducerTestBranchWithTrueConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        for hint in rt::values_in(BRANCH_HINTS.p()) {
            let mut hint_done = false;
            while !hint_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            130,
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
                        {
                            let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                            let branch = TFGraph::new_node_node_operator_node(
                                GraphTest::graph(this as *mut GraphTest),
                                CommonOperatorBuilder::branch(
                                    GraphTest::common(this as *mut GraphTest),
                                    hint,
                                    BranchSemantics::Unspecified,
                                ),
                                GraphTest::true_constant(this as *mut GraphTest),
                                control,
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
                            rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
                            {
                                rt::temp!(t, Matcher<*mut Node>);
                                rt::temp!(t_3, Matcher<*mut Node>);
                                rt::temp!(t_2, MockSpec<TupleNodePtrMatcher>);
                                MockAdvancedReducerEditor::gmock_replace(
                                    t_2.p(),
                                    editor as *mut MockAdvancedReducerEditor,
                                    {
                                        <Matcher<*mut Node>>::construct_from_value(t.p(), if_true);
                                        t.live()
                                    },
                                    {
                                        <Matcher<*mut Node>>::construct_from_value(t_3.p(), control);
                                        t_3.live()
                                    },
                                );
                                MockSpec::<TupleNodePtrMatcher>::internal_expected_at::<
                                    tuple_2<*mut Node, *mut Node>,
                                    function_111,
                                >(
                                    MockSpec::<TupleNodePtrMatcher>::call(
                                        t_2.live(),
                                        WithoutMatchers::get(),
                                        std::ptr::null_mut::<rt::c_void>(),
                                    ),
                                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                    137,
                                    c"editor".as_ptr(),
                                    c"Replace(if_true, control)".as_ptr(),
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
                                        <Matcher<*mut Node>>::construct_from_value(t.p(), if_false);
                                        t.live()
                                    },
                                    {
                                        is_dead(t_2.p());
                                        t_2.live()
                                    },
                                );
                                MockSpec::<TupleNodePtrMatcher>::internal_expected_at::<
                                    tuple_2<*mut Node, *mut Node>,
                                    function_111,
                                >(
                                    MockSpec::<TupleNodePtrMatcher>::call(
                                        t_3.live(),
                                        WithoutMatchers::get(),
                                        std::ptr::null_mut::<rt::c_void>(),
                                    ),
                                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                    138,
                                    c"editor".as_ptr(),
                                    c"Replace(if_false, IsDead())".as_ptr(),
                                );
                            }
                            let r = CommonOperatorReducerTest::reduce_advanced_reducer_editor(
                                this as *mut CommonOperatorReducerTest,
                                editor as *mut AdvancedReducerEditor,
                                branch,
                                BranchSemantics::JS,
                                MachineOperatorBuilder::NO_FLAGS,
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
                                                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc"
                                                        .as_ptr(),
                                                __size: 65,
                                                _of: std::marker::PhantomData,
                                            },
                                            140,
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
                                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc"
                                                .as_ptr(),
                                            141,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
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

pub static COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_TRUE_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_branch_with_true_constant_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_TRUE_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorReducerTestBranchWithTrueConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchWithTrueConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    129,
                );
                t_2.live()
            },
            get_type_id_common_operator_reducer_test(),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                129,
            ),
            UniquePtrCommonOperatorReducerTestBranchWithTrueConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorReducerTestBranchWithTrueConstantTest>>(TestFactoryImplVtable::<CommonOperatorReducerTestBranchWithTrueConstantTest>::new_common_operator_reducer_test_branch_with_true_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTestBranchWithTrueConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorReducerTest::construct(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_TRUE_CONSTANT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonOperatorReducerTest::destroy(this as *mut CommonOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestBranchWithTrueConstantTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestBranchWithTrueConstantTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestBranchWithTrueConstantTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestBranchWithTrueConstantTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestBranchWithTrueConstantTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestBranchWithTrueConstantTest),
    pub setup:
        unsafe fn(*mut CommonOperatorReducerTestBranchWithTrueConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_TRUE_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestBranchWithTrueConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTestBranchWithTrueConstantTestVtable {
        destroy: CommonOperatorReducerTestBranchWithTrueConstantTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorReducerTestBranchWithTrueConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorReducerTestBranchWithTrueConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestBranchWithBooleanNotTest {
    pub base: CommonOperatorReducerTest,
}

impl CommonOperatorReducerTestBranchWithBooleanNotTest {
    pub unsafe fn test_body(this: *mut Self) {
        let value = GraphTest::parameter(this as *mut GraphTest, 0);
        for hint in rt::values_in(BRANCH_HINTS.p()) {
            let mut hint_done = false;
            while !hint_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            148,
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
                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                        let branch = TFGraph::new_node_node_operator_node(
                            GraphTest::graph(this as *mut GraphTest),
                            CommonOperatorBuilder::branch(
                                GraphTest::common(this as *mut GraphTest),
                                hint,
                                BranchSemantics::Unspecified,
                            ),
                            TFGraph::new_node_operator_node(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::boolean_not(CommonOperatorReducerTest::simplified(
                                    this as *mut CommonOperatorReducerTest,
                                )),
                                value,
                            ),
                            control,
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
                        let r = CommonOperatorReducerTest::reduce(
                            this as *mut CommonOperatorReducerTest,
                            branch,
                            BranchSemantics::JS,
                            MachineOperatorBuilder::NO_FLAGS,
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
                                                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size: 65,
                                            _of: std::marker::PhantomData,
                                        },
                                        156,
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
                                c"branch".as_ptr(),
                                c"r.replacement()".as_ptr(),
                                &raw const branch,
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
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                        157,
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
                                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                                    is_branch(
                                        t_3.p(),
                                        {
                                            <Matcher<*mut Node>>::construct_from_value(t.p(), value);
                                            t.live()
                                        },
                                        {
                                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), control);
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
                                >(
                                    &raw mut gtest_ar, t_4.live(), c"branch".as_ptr(), &raw const branch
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
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                        158,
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
                                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                                    is_if_true(t_2.p(), {
                                        <Matcher<*mut Node>>::construct_from_value(t.p(), branch);
                                        t.live()
                                    });
                                    t_2.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                    *mut Node,
                                    *mut Node,
                                    0,
                                    MatcherCastImplNodePtrMatcherNode,
                                >(
                                    &raw mut gtest_ar, t_3.live(), c"if_false".as_ptr(), &raw const if_false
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
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                        159,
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
                                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                                    is_if_false(t_2.p(), {
                                        <Matcher<*mut Node>>::construct_from_value(t.p(), branch);
                                        t.live()
                                    });
                                    t_2.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                    *mut Node,
                                    *mut Node,
                                    0,
                                    MatcherCastImplNodePtrMatcherNode,
                                >(
                                    &raw mut gtest_ar, t_3.live(), c"if_true".as_ptr(), &raw const if_true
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
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                        160,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<BranchHint, BranchHint>(
                                &raw mut gtest_ar,
                                c"NegateBranchHint(hint)".as_ptr(),
                                c"BranchHintOf(branch->op())".as_ptr(),
                                &negate_branch_hint(hint),
                                &branch_hint_of(Node::op(branch)),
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
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                        161,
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

pub static COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_BOOLEAN_NOT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_branch_with_boolean_not_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_BOOLEAN_NOT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorReducerTestBranchWithBooleanNotTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchWithBooleanNot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    146,
                );
                t_2.live()
            },
            get_type_id_common_operator_reducer_test(),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                146,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                146,
            ),
            UniquePtrCommonOperatorReducerTestBranchWithBooleanNotTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorReducerTestBranchWithBooleanNotTest>>(TestFactoryImplVtable::<CommonOperatorReducerTestBranchWithBooleanNotTest>::new_common_operator_reducer_test_branch_with_boolean_not_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTestBranchWithBooleanNotTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorReducerTest::construct(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_BOOLEAN_NOT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonOperatorReducerTest::destroy(this as *mut CommonOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestBranchWithBooleanNotTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestBranchWithBooleanNotTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestBranchWithBooleanNotTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestBranchWithBooleanNotTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestBranchWithBooleanNotTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestBranchWithBooleanNotTest),
    pub setup: unsafe fn(*mut CommonOperatorReducerTestBranchWithBooleanNotTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_BOOLEAN_NOT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestBranchWithBooleanNotTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTestBranchWithBooleanNotTestVtable {
        destroy: CommonOperatorReducerTestBranchWithBooleanNotTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorReducerTestBranchWithBooleanNotTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorReducerTestBranchWithBooleanNotTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestBranchWithSelectTest {
    pub base: CommonOperatorReducerTest,
}

impl CommonOperatorReducerTestBranchWithSelectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let value = GraphTest::parameter(this as *mut GraphTest, 0);
        for hint in rt::values_in(BRANCH_HINTS.p()) {
            let mut hint_done = false;
            while !hint_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            167,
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
                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                        let branch = TFGraph::new_node_node_operator_node(
                            GraphTest::graph(this as *mut GraphTest),
                            CommonOperatorBuilder::branch(
                                GraphTest::common(this as *mut GraphTest),
                                hint,
                                BranchSemantics::Unspecified,
                            ),
                            TFGraph::new_node_node_node_operator_3(
                                GraphTest::graph(this as *mut GraphTest),
                                CommonOperatorBuilder::select(
                                    GraphTest::common(this as *mut GraphTest),
                                    MachineRepresentation::Tagged,
                                    BranchHint::None,
                                    BranchSemantics::Unspecified,
                                ),
                                value,
                                GraphTest::false_constant(this as *mut GraphTest),
                                GraphTest::true_constant(this as *mut GraphTest),
                            ),
                            control,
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
                        let r = CommonOperatorReducerTest::reduce(
                            this as *mut CommonOperatorReducerTest,
                            branch,
                            BranchSemantics::JS,
                            MachineOperatorBuilder::NO_FLAGS,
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
                                                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size: 65,
                                            _of: std::marker::PhantomData,
                                        },
                                        177,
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
                                c"branch".as_ptr(),
                                c"r.replacement()".as_ptr(),
                                &raw const branch,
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
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                        178,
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
                                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                                    is_branch(
                                        t_3.p(),
                                        {
                                            <Matcher<*mut Node>>::construct_from_value(t.p(), value);
                                            t.live()
                                        },
                                        {
                                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), control);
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
                                >(
                                    &raw mut gtest_ar, t_4.live(), c"branch".as_ptr(), &raw const branch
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
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                        179,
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
                                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                                    is_if_true(t_2.p(), {
                                        <Matcher<*mut Node>>::construct_from_value(t.p(), branch);
                                        t.live()
                                    });
                                    t_2.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                    *mut Node,
                                    *mut Node,
                                    0,
                                    MatcherCastImplNodePtrMatcherNode,
                                >(
                                    &raw mut gtest_ar, t_3.live(), c"if_false".as_ptr(), &raw const if_false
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
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                        180,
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
                                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                                    is_if_false(t_2.p(), {
                                        <Matcher<*mut Node>>::construct_from_value(t.p(), branch);
                                        t.live()
                                    });
                                    t_2.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                    *mut Node,
                                    *mut Node,
                                    0,
                                    MatcherCastImplNodePtrMatcherNode,
                                >(
                                    &raw mut gtest_ar, t_3.live(), c"if_true".as_ptr(), &raw const if_true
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
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                        181,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<BranchHint, BranchHint>(
                                &raw mut gtest_ar,
                                c"NegateBranchHint(hint)".as_ptr(),
                                c"BranchHintOf(branch->op())".as_ptr(),
                                &negate_branch_hint(hint),
                                &branch_hint_of(Node::op(branch)),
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
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                        182,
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

pub static COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_SELECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_branch_with_select_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_SELECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorReducerTestBranchWithSelectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BranchWithSelect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    165,
                );
                t_2.live()
            },
            get_type_id_common_operator_reducer_test(),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                165,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                165,
            ),
            UniquePtrCommonOperatorReducerTestBranchWithSelectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorReducerTestBranchWithSelectTest>>(TestFactoryImplVtable::<CommonOperatorReducerTestBranchWithSelectTest>::new_common_operator_reducer_test_branch_with_select_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTestBranchWithSelectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorReducerTest::construct(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_SELECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonOperatorReducerTest::destroy(this as *mut CommonOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestBranchWithSelectTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestBranchWithSelectTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestBranchWithSelectTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestBranchWithSelectTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestBranchWithSelectTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestBranchWithSelectTest),
    pub setup: unsafe fn(*mut CommonOperatorReducerTestBranchWithSelectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestBranchWithSelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTestBranchWithSelectTestVtable {
        destroy: CommonOperatorReducerTestBranchWithSelectTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorReducerTestBranchWithSelectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorReducerTestBranchWithSelectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// Merge

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestMergeOfUnusedDiamond0Test {
    pub base: CommonOperatorReducerTest,
}

impl CommonOperatorReducerTestMergeOfUnusedDiamond0Test {
    pub unsafe fn test_body(this: *mut Self) {
        let value = GraphTest::parameter(this as *mut GraphTest, 0);
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let branch = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::branch(
                GraphTest::common(this as *mut GraphTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            value,
            control,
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
        let r = CommonOperatorReducerTest::reduce(
            this as *mut CommonOperatorReducerTest,
            TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
                if_true,
                if_false,
            ),
            BranchSemantics::JS,
            MachineOperatorBuilder::NO_FLAGS,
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
                            __data: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        199,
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
                c"control".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const control,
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        200,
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
                >(&raw mut gtest_ar, t_2.live(), c"branch".as_ptr(), &raw const branch);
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        201,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_MERGE_OF_UNUSED_DIAMOND0_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_merge_of_unused_diamond0_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_MERGE_OF_UNUSED_DIAMOND0_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorReducerTestMergeOfUnusedDiamond0Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MergeOfUnusedDiamond0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    190,
                );
                t_2.live()
            },
            get_type_id_common_operator_reducer_test(),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                190,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                190,
            ),
            UniquePtrCommonOperatorReducerTestMergeOfUnusedDiamond0Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorReducerTestMergeOfUnusedDiamond0Test>>(TestFactoryImplVtable::<CommonOperatorReducerTestMergeOfUnusedDiamond0Test>::new_common_operator_reducer_test_merge_of_unused_diamond0_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTestMergeOfUnusedDiamond0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorReducerTest::construct(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_REDUCER_TEST_MERGE_OF_UNUSED_DIAMOND0_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Merge
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonOperatorReducerTest::destroy(this as *mut CommonOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestMergeOfUnusedDiamond0TestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestMergeOfUnusedDiamond0Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestMergeOfUnusedDiamond0Test),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestMergeOfUnusedDiamond0Test),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestMergeOfUnusedDiamond0Test),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestMergeOfUnusedDiamond0Test),
    pub setup: unsafe fn(*mut CommonOperatorReducerTestMergeOfUnusedDiamond0Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_MERGE_OF_UNUSED_DIAMOND0_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestMergeOfUnusedDiamond0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTestMergeOfUnusedDiamond0TestVtable {
        destroy: CommonOperatorReducerTestMergeOfUnusedDiamond0Test::destroy,
        delete: |p0| unsafe {
            CommonOperatorReducerTestMergeOfUnusedDiamond0Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorReducerTestMergeOfUnusedDiamond0Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestMergeOfUnusedDiamond1Test {
    pub base: CommonOperatorReducerTest,
}

impl CommonOperatorReducerTestMergeOfUnusedDiamond1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let value = GraphTest::parameter(this as *mut GraphTest, 0);
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let branch = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::branch(
                GraphTest::common(this as *mut GraphTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            value,
            control,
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
        let r = CommonOperatorReducerTest::reduce(
            this as *mut CommonOperatorReducerTest,
            TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
                if_false,
                if_true,
            ),
            BranchSemantics::JS,
            MachineOperatorBuilder::NO_FLAGS,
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
                            __data: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        214,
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
                c"control".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const control,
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        215,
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
                >(&raw mut gtest_ar, t_2.live(), c"branch".as_ptr(), &raw const branch);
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        216,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_MERGE_OF_UNUSED_DIAMOND1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_merge_of_unused_diamond1_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_MERGE_OF_UNUSED_DIAMOND1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorReducerTestMergeOfUnusedDiamond1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MergeOfUnusedDiamond1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    205,
                );
                t_2.live()
            },
            get_type_id_common_operator_reducer_test(),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                205,
            ),
            UniquePtrCommonOperatorReducerTestMergeOfUnusedDiamond1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorReducerTestMergeOfUnusedDiamond1Test>>(TestFactoryImplVtable::<CommonOperatorReducerTestMergeOfUnusedDiamond1Test>::new_common_operator_reducer_test_merge_of_unused_diamond1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTestMergeOfUnusedDiamond1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorReducerTest::construct(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_REDUCER_TEST_MERGE_OF_UNUSED_DIAMOND1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonOperatorReducerTest::destroy(this as *mut CommonOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestMergeOfUnusedDiamond1TestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestMergeOfUnusedDiamond1Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestMergeOfUnusedDiamond1Test),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestMergeOfUnusedDiamond1Test),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestMergeOfUnusedDiamond1Test),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestMergeOfUnusedDiamond1Test),
    pub setup: unsafe fn(*mut CommonOperatorReducerTestMergeOfUnusedDiamond1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_MERGE_OF_UNUSED_DIAMOND1_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestMergeOfUnusedDiamond1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTestMergeOfUnusedDiamond1TestVtable {
        destroy: CommonOperatorReducerTestMergeOfUnusedDiamond1Test::destroy,
        delete: |p0| unsafe {
            CommonOperatorReducerTestMergeOfUnusedDiamond1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorReducerTestMergeOfUnusedDiamond1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// effect_phi

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestEffectPhiWithMergeTest {
    pub base: CommonOperatorReducerTest,
}

impl CommonOperatorReducerTestEffectPhiWithMergeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let max_inputs: i32 = 64;
        rt::local!(inputs, [*mut Node; 64]);
        let input = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), OP0.p());
        let mut input_count_i: i32 = 2;
        while input_count_i <= max_inputs - 1 {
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
                                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                228,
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
                            {
                                let value_input_count = input_count.wrapping_sub(1);
                                for i in 0..value_input_count {
                                    *(inputs as *mut *mut Node).offset(i as isize) =
                                        TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                }
                                let merge = TFGraph::new_node_with_input_count(
                                    GraphTest::graph(this as *mut GraphTest),
                                    CommonOperatorBuilder::merge(
                                        GraphTest::common(this as *mut GraphTest),
                                        value_input_count,
                                    ),
                                    value_input_count,
                                    inputs as *const *mut Node,
                                    false,
                                );
                                for i in 0..value_input_count {
                                    *(inputs as *mut *mut Node).offset(i as isize) = input;
                                }
                                *(inputs as *mut *mut Node).offset(value_input_count as isize) = merge;
                                rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
                                {
                                    rt::temp!(t, Matcher<*mut Node>);
                                    rt::temp!(t_2, MockSpec_3);
                                    MockAdvancedReducerEditor::gmock_revisit(
                                        t_2.p(),
                                        editor as *mut MockAdvancedReducerEditor,
                                        {
                                            <Matcher<*mut Node>>::construct_from_value(t.p(), merge);
                                            t.live()
                                        },
                                    );
                                    MockSpec_3::internal_expected_at::<
                                        tuple<*mut Node>,
                                        function<*const __policy_storage, *mut Node>,
                                    >(
                                        MockSpec_3::call(
                                            t_2.live(),
                                            WithoutMatchers::get(),
                                            std::ptr::null_mut::<rt::c_void>(),
                                        ),
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                        240,
                                        c"editor".as_ptr(),
                                        c"Revisit(merge)".as_ptr(),
                                    );
                                }
                                let r = CommonOperatorReducerTest::reduce_advanced_reducer_editor(
                                    this as *mut CommonOperatorReducerTest,
                                    editor as *mut AdvancedReducerEditor,
                                    TFGraph::new_node_with_input_count(
                                        GraphTest::graph(this as *mut GraphTest),
                                        CommonOperatorBuilder::effect_phi(
                                            GraphTest::common(this as *mut GraphTest),
                                            value_input_count,
                                        ),
                                        input_count,
                                        inputs as *const *mut Node,
                                        false,
                                    ),
                                    BranchSemantics::JS,
                                    MachineOperatorBuilder::NO_FLAGS,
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
                                            AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(), __size: 65, _of: std::marker::PhantomData }, 246, <basic_string<i8>>::to_string_view({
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
                                    EqHelper::compare::<*mut Node, *mut Node>(
                                        &raw mut gtest_ar,
                                        c"input".as_ptr(),
                                        c"r.replacement()".as_ptr(),
                                        &raw const input,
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
                                                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                                247,
                                                AssertionResult::failure_message(&raw const gtest_ar),
                                            );
                                            AssertHelper::assign(t_2.live(), a);
                                        }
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

pub static COMMON_OPERATOR_REDUCER_TEST_EFFECT_PHI_WITH_MERGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_effect_phi_with_merge_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_EFFECT_PHI_WITH_MERGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorReducerTestEffectPhiWithMergeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EffectPhiWithMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    224,
                );
                t_2.live()
            },
            get_type_id_common_operator_reducer_test(),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                224,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                224,
            ),
            UniquePtrCommonOperatorReducerTestEffectPhiWithMergeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorReducerTestEffectPhiWithMergeTest>>(TestFactoryImplVtable::<CommonOperatorReducerTestEffectPhiWithMergeTest>::new_common_operator_reducer_test_effect_phi_with_merge_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTestEffectPhiWithMergeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorReducerTest::construct(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_REDUCER_TEST_EFFECT_PHI_WITH_MERGE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // effect_phi
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonOperatorReducerTest::destroy(this as *mut CommonOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestEffectPhiWithMergeTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestEffectPhiWithMergeTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestEffectPhiWithMergeTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestEffectPhiWithMergeTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestEffectPhiWithMergeTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestEffectPhiWithMergeTest),
    pub setup: unsafe fn(*mut CommonOperatorReducerTestEffectPhiWithMergeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_EFFECT_PHI_WITH_MERGE_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestEffectPhiWithMergeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTestEffectPhiWithMergeTestVtable {
        destroy: CommonOperatorReducerTestEffectPhiWithMergeTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorReducerTestEffectPhiWithMergeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorReducerTestEffectPhiWithMergeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestEffectPhiWithLoopTest {
    pub base: CommonOperatorReducerTest,
}

impl CommonOperatorReducerTestEffectPhiWithLoopTest {
    pub unsafe fn test_body(this: *mut Self) {
        let e0 = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), OP0.p());
        let loop_ = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::loop_(GraphTest::common(this as *mut GraphTest), 2, &FeedbackSource::new()),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        Node::replace_input(loop_, 1, loop_);
        let ephi = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::effect_phi(GraphTest::common(this as *mut GraphTest), 2),
            e0,
            e0,
            loop_,
        );
        Node::replace_input(ephi, 1, ephi);
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, MockSpec_3);
            MockAdvancedReducerEditor::gmock_revisit(t_2.p(), editor as *mut MockAdvancedReducerEditor, {
                <Matcher<*mut Node>>::construct_from_value(t.p(), loop_);
                t.live()
            });
            MockSpec_3::internal_expected_at::<tuple<*mut Node>, function<*const __policy_storage, *mut Node>>(
                MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                260,
                c"editor".as_ptr(),
                c"Revisit(loop)".as_ptr(),
            );
        }
        let r = CommonOperatorReducerTest::reduce_advanced_reducer_editor(
            this as *mut CommonOperatorReducerTest,
            editor as *mut AdvancedReducerEditor,
            ephi,
            BranchSemantics::JS,
            MachineOperatorBuilder::NO_FLAGS,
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
                            __data: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        262,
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
                c"e0".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const e0,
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        263,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_EFFECT_PHI_WITH_LOOP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_effect_phi_with_loop_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_EFFECT_PHI_WITH_LOOP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorReducerTestEffectPhiWithLoopTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EffectPhiWithLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    252,
                );
                t_2.live()
            },
            get_type_id_common_operator_reducer_test(),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                252,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                252,
            ),
            UniquePtrCommonOperatorReducerTestEffectPhiWithLoopTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorReducerTestEffectPhiWithLoopTest>>(TestFactoryImplVtable::<CommonOperatorReducerTestEffectPhiWithLoopTest>::new_common_operator_reducer_test_effect_phi_with_loop_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTestEffectPhiWithLoopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorReducerTest::construct(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_REDUCER_TEST_EFFECT_PHI_WITH_LOOP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonOperatorReducerTest::destroy(this as *mut CommonOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestEffectPhiWithLoopTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestEffectPhiWithLoopTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestEffectPhiWithLoopTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestEffectPhiWithLoopTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestEffectPhiWithLoopTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestEffectPhiWithLoopTest),
    pub setup: unsafe fn(*mut CommonOperatorReducerTestEffectPhiWithLoopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_EFFECT_PHI_WITH_LOOP_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestEffectPhiWithLoopTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTestEffectPhiWithLoopTestVtable {
        destroy: CommonOperatorReducerTestEffectPhiWithLoopTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorReducerTestEffectPhiWithLoopTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorReducerTestEffectPhiWithLoopTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// Phi

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestPhiWithMergeTest {
    pub base: CommonOperatorReducerTest,
}

impl CommonOperatorReducerTestPhiWithMergeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let max_inputs: i32 = 64;
        rt::local!(inputs, [*mut Node; 64]);
        let input = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), OP0.p());
        let mut input_count_i: i32 = 2;
        while input_count_i <= max_inputs - 1 {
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
                                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                275,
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
                            let value_input_count = input_count.wrapping_sub(1);
                            for rep in rt::values_in(MACHINE_REPRESENTATIONS.p()) {
                                let mut rep_done = false;
                                while !rep_done {
                                    {
                                        rt::local!(gtest_trace_2, ScopedTrace);
                                        {
                                            rt::temp!(t, Message);
                                            ScopedTrace::construct_message(
                                                gtest_trace_2,
                                                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                                277,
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
                                        let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                        while !rep_done {
                                            {
                                                for i in 0..value_input_count {
                                                    *(inputs as *mut *mut Node).offset(i as isize) =
                                                        TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                }
                                                let merge = TFGraph::new_node_with_input_count(
                                                    GraphTest::graph(this as *mut GraphTest),
                                                    CommonOperatorBuilder::merge(
                                                        GraphTest::common(this as *mut GraphTest),
                                                        value_input_count,
                                                    ),
                                                    value_input_count,
                                                    inputs as *const *mut Node,
                                                    false,
                                                );
                                                for i in 0..value_input_count {
                                                    *(inputs as *mut *mut Node).offset(i as isize) = input;
                                                }
                                                *(inputs as *mut *mut Node).offset(value_input_count as isize) = merge;
                                                rt::object!(
                                                    editor = StrictMock::<MockAdvancedReducerEditor>::construct()
                                                );
                                                {
                                                    rt::temp!(t, Matcher<*mut Node>);
                                                    rt::temp!(t_2, MockSpec_3);
                                                    MockAdvancedReducerEditor::gmock_revisit(
                                                        t_2.p(),
                                                        editor as *mut MockAdvancedReducerEditor,
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t.p(), merge);
                                                            t.live()
                                                        },
                                                    );
                                                    MockSpec_3::internal_expected_at::<tuple<*mut Node>, function<*const __policy_storage, *mut Node>>(MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()), c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(), 288, c"editor".as_ptr(), c"Revisit(merge)".as_ptr());
                                                }
                                                let r = CommonOperatorReducerTest::reduce_advanced_reducer_editor(
                                                    this as *mut CommonOperatorReducerTest,
                                                    editor as *mut AdvancedReducerEditor,
                                                    TFGraph::new_node_with_input_count(
                                                        GraphTest::graph(this as *mut GraphTest),
                                                        CommonOperatorBuilder::phi(
                                                            GraphTest::common(this as *mut GraphTest),
                                                            rep,
                                                            value_input_count,
                                                        ),
                                                        input_count,
                                                        inputs as *const *mut Node,
                                                        false,
                                                    ),
                                                    BranchSemantics::JS,
                                                    MachineOperatorBuilder::NO_FLAGS,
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
                                                            AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(), __size: 65, _of: std::marker::PhantomData }, 294, <basic_string<i8>>::to_string_view({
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
                                                    EqHelper::compare::<*mut Node, *mut Node>(
                                                        &raw mut gtest_ar,
                                                        c"input".as_ptr(),
                                                        c"r.replacement()".as_ptr(),
                                                        &raw const input,
                                                        &r.replacement(),
                                                    );
                                                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                        {
                                                            rt::temp!(t, Message);
                                                            rt::temp!(t_2, AssertHelper);
                                                            Message::construct(t.p());
                                                            let a = t.live() as *const Message;
                                                            AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(), 295, AssertionResult::failure_message(&raw const gtest_ar));
                                                            AssertHelper::assign(t_2.live(), a);
                                                        }
                                                    }
                                                }
                                            }
                                            rep_done = true;
                                        }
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

pub static COMMON_OPERATOR_REDUCER_TEST_PHI_WITH_MERGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_phi_with_merge_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_PHI_WITH_MERGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorReducerTestPhiWithMergeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PhiWithMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    271,
                );
                t_2.live()
            },
            get_type_id_common_operator_reducer_test(),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                271,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                271,
            ),
            UniquePtrCommonOperatorReducerTestPhiWithMergeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorReducerTestPhiWithMergeTest>>(TestFactoryImplVtable::<CommonOperatorReducerTestPhiWithMergeTest>::new_common_operator_reducer_test_phi_with_merge_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTestPhiWithMergeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorReducerTest::construct(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_REDUCER_TEST_PHI_WITH_MERGE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Phi
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonOperatorReducerTest::destroy(this as *mut CommonOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestPhiWithMergeTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestPhiWithMergeTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestPhiWithMergeTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestPhiWithMergeTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestPhiWithMergeTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestPhiWithMergeTest),
    pub setup: unsafe fn(*mut CommonOperatorReducerTestPhiWithMergeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_PHI_WITH_MERGE_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestPhiWithMergeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTestPhiWithMergeTestVtable {
        destroy: CommonOperatorReducerTestPhiWithMergeTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorReducerTestPhiWithMergeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorReducerTestPhiWithMergeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestPhiWithLoopTest {
    pub base: CommonOperatorReducerTest,
}

impl CommonOperatorReducerTestPhiWithLoopTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let loop_ = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::loop_(GraphTest::common(this as *mut GraphTest), 2, &FeedbackSource::new()),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        Node::replace_input(loop_, 1, loop_);
        let phi = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::phi(GraphTest::common(this as *mut GraphTest), MachineRepresentation::Tagged, 2),
            p0,
            p0,
            loop_,
        );
        Node::replace_input(phi, 1, phi);
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, MockSpec_3);
            MockAdvancedReducerEditor::gmock_revisit(t_2.p(), editor as *mut MockAdvancedReducerEditor, {
                <Matcher<*mut Node>>::construct_from_value(t.p(), loop_);
                t.live()
            });
            MockSpec_3::internal_expected_at::<tuple<*mut Node>, function<*const __policy_storage, *mut Node>>(
                MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                310,
                c"editor".as_ptr(),
                c"Revisit(loop)".as_ptr(),
            );
        }
        let r = CommonOperatorReducerTest::reduce_advanced_reducer_editor(
            this as *mut CommonOperatorReducerTest,
            editor as *mut AdvancedReducerEditor,
            phi,
            BranchSemantics::Machine,
            MachineOperatorBuilder::NO_FLAGS,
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
                            __data: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size: 65,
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
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"p0".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const p0,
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        313,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_PHI_WITH_LOOP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_phi_with_loop_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_PHI_WITH_LOOP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorReducerTestPhiWithLoopTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PhiWithLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    301,
                );
                t_2.live()
            },
            get_type_id_common_operator_reducer_test(),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                301,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                301,
            ),
            UniquePtrCommonOperatorReducerTestPhiWithLoopTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorReducerTestPhiWithLoopTest>>(TestFactoryImplVtable::<CommonOperatorReducerTestPhiWithLoopTest>::new_common_operator_reducer_test_phi_with_loop_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTestPhiWithLoopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorReducerTest::construct(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_REDUCER_TEST_PHI_WITH_LOOP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonOperatorReducerTest::destroy(this as *mut CommonOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestPhiWithLoopTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestPhiWithLoopTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestPhiWithLoopTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestPhiWithLoopTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestPhiWithLoopTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestPhiWithLoopTest),
    pub setup: unsafe fn(*mut CommonOperatorReducerTestPhiWithLoopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_PHI_WITH_LOOP_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestPhiWithLoopTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTestPhiWithLoopTestVtable {
        destroy: CommonOperatorReducerTestPhiWithLoopTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorReducerTestPhiWithLoopTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorReducerTestPhiWithLoopTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestPhiToFloat32AbsTest {
    pub base: CommonOperatorReducerTest,
}

impl CommonOperatorReducerTestPhiToFloat32AbsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let c0 = GraphTest::float32_constant(this as *mut GraphTest, 0.0f64 as f32);
        let check = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::float32_less_than(CommonOperatorReducerTest::machine(
                this as *mut CommonOperatorReducerTest,
            )),
            c0,
            p0,
        );
        let branch = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::branch(
                GraphTest::common(this as *mut GraphTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            check,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let if_true = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let vtrue = p0;
        let if_false = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let vfalse = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::float32_sub(CommonOperatorReducerTest::machine(
                this as *mut CommonOperatorReducerTest,
            )),
            c0,
            p0,
        );
        let merge = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
            if_true,
            if_false,
        );
        let phi = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::phi(GraphTest::common(this as *mut GraphTest), MachineRepresentation::Float32, 2),
            vtrue,
            vfalse,
            merge,
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, MockSpec_3);
            MockAdvancedReducerEditor::gmock_revisit(t_2.p(), editor as *mut MockAdvancedReducerEditor, {
                <Matcher<*mut Node>>::construct_from_value(t.p(), merge);
                t.live()
            });
            MockSpec_3::internal_expected_at::<tuple<*mut Node>, function<*const __policy_storage, *mut Node>>(
                MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                330,
                c"editor".as_ptr(),
                c"Revisit(merge)".as_ptr(),
            );
        }
        let r = CommonOperatorReducerTest::reduce_advanced_reducer_editor(
            this as *mut CommonOperatorReducerTest,
            editor as *mut AdvancedReducerEditor,
            phi,
            BranchSemantics::Machine,
            MachineOperatorBuilder::NO_FLAGS,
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
                            __data: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        332,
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
                    is_float32_abs(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), p0);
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        333,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_PHI_TO_FLOAT32_ABS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_phi_to_float32_abs_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_PHI_TO_FLOAT32_ABS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorReducerTestPhiToFloat32AbsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PhiToFloat32Abs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    317,
                );
                t_2.live()
            },
            get_type_id_common_operator_reducer_test(),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                317,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                317,
            ),
            UniquePtrCommonOperatorReducerTestPhiToFloat32AbsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorReducerTestPhiToFloat32AbsTest>>(TestFactoryImplVtable::<CommonOperatorReducerTestPhiToFloat32AbsTest>::new_common_operator_reducer_test_phi_to_float32_abs_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTestPhiToFloat32AbsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorReducerTest::construct(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_REDUCER_TEST_PHI_TO_FLOAT32_ABS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonOperatorReducerTest::destroy(this as *mut CommonOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestPhiToFloat32AbsTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestPhiToFloat32AbsTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestPhiToFloat32AbsTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestPhiToFloat32AbsTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestPhiToFloat32AbsTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestPhiToFloat32AbsTest),
    pub setup: unsafe fn(*mut CommonOperatorReducerTestPhiToFloat32AbsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_PHI_TO_FLOAT32_ABS_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestPhiToFloat32AbsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTestPhiToFloat32AbsTestVtable {
        destroy: CommonOperatorReducerTestPhiToFloat32AbsTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorReducerTestPhiToFloat32AbsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorReducerTestPhiToFloat32AbsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestPhiToFloat64AbsTest {
    pub base: CommonOperatorReducerTest,
}

impl CommonOperatorReducerTestPhiToFloat64AbsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let c0 = GraphTest::float64_constant(this as *mut GraphTest, 0.0);
        let check = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::float64_less_than(CommonOperatorReducerTest::machine(
                this as *mut CommonOperatorReducerTest,
            )),
            c0,
            p0,
        );
        let branch = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::branch(
                GraphTest::common(this as *mut GraphTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            check,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let if_true = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let vtrue = p0;
        let if_false = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let vfalse = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::float64_sub(CommonOperatorReducerTest::machine(
                this as *mut CommonOperatorReducerTest,
            )),
            c0,
            p0,
        );
        let merge = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
            if_true,
            if_false,
        );
        let phi = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::phi(GraphTest::common(this as *mut GraphTest), MachineRepresentation::Float64, 2),
            vtrue,
            vfalse,
            merge,
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, MockSpec_3);
            MockAdvancedReducerEditor::gmock_revisit(t_2.p(), editor as *mut MockAdvancedReducerEditor, {
                <Matcher<*mut Node>>::construct_from_value(t.p(), merge);
                t.live()
            });
            MockSpec_3::internal_expected_at::<tuple<*mut Node>, function<*const __policy_storage, *mut Node>>(
                MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                350,
                c"editor".as_ptr(),
                c"Revisit(merge)".as_ptr(),
            );
        }
        let r = CommonOperatorReducerTest::reduce_advanced_reducer_editor(
            this as *mut CommonOperatorReducerTest,
            editor as *mut AdvancedReducerEditor,
            phi,
            BranchSemantics::Machine,
            MachineOperatorBuilder::NO_FLAGS,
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
                            __data: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        352,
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
                    is_float64_abs(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), p0);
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        353,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_PHI_TO_FLOAT64_ABS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_phi_to_float64_abs_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_PHI_TO_FLOAT64_ABS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorReducerTestPhiToFloat64AbsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PhiToFloat64Abs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    337,
                );
                t_2.live()
            },
            get_type_id_common_operator_reducer_test(),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                337,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                337,
            ),
            UniquePtrCommonOperatorReducerTestPhiToFloat64AbsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorReducerTestPhiToFloat64AbsTest>>(TestFactoryImplVtable::<CommonOperatorReducerTestPhiToFloat64AbsTest>::new_common_operator_reducer_test_phi_to_float64_abs_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTestPhiToFloat64AbsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorReducerTest::construct(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_REDUCER_TEST_PHI_TO_FLOAT64_ABS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonOperatorReducerTest::destroy(this as *mut CommonOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestPhiToFloat64AbsTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestPhiToFloat64AbsTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestPhiToFloat64AbsTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestPhiToFloat64AbsTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestPhiToFloat64AbsTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestPhiToFloat64AbsTest),
    pub setup: unsafe fn(*mut CommonOperatorReducerTestPhiToFloat64AbsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_PHI_TO_FLOAT64_ABS_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestPhiToFloat64AbsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTestPhiToFloat64AbsTestVtable {
        destroy: CommonOperatorReducerTestPhiToFloat64AbsTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorReducerTestPhiToFloat64AbsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorReducerTestPhiToFloat64AbsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// Return

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest {
    pub base: CommonOperatorReducerTest,
}

impl CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let cond = GraphTest::parameter(this as *mut GraphTest, 2);
        let branch = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::branch(
                GraphTest::common(this as *mut GraphTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            cond,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let if_true = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let etrue = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let vtrue = GraphTest::parameter(this as *mut GraphTest, 0);
        let if_false = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let efalse = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let vfalse = GraphTest::parameter(this as *mut GraphTest, 1);
        let merge = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
            if_true,
            if_false,
        );
        let ephi = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::effect_phi(GraphTest::common(this as *mut GraphTest), 2),
            etrue,
            efalse,
            merge,
        );
        let phi = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::phi(GraphTest::common(this as *mut GraphTest), MachineRepresentation::Tagged, 2),
            vtrue,
            vfalse,
            merge,
        );
        let zero = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), 0),
        );
        let ret_ = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::return_(GraphTest::common(this as *mut GraphTest), 1),
            zero,
            phi,
            ephi,
            merge,
        );
        TFGraph::set_end(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::end(GraphTest::common(this as *mut GraphTest), 1),
                ret_,
            ),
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
                    <Matcher<*mut Node>>::construct_from_value(t.p(), merge);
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
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                379,
                c"editor".as_ptr(),
                c"Replace(merge, IsDead())".as_ptr(),
            );
        }
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, MockSpec_3);
            MockAdvancedReducerEditor::gmock_revisit(t_2.p(), editor as *mut MockAdvancedReducerEditor, {
                <Matcher<*mut Node>>::construct_from_value(
                    t.p(),
                    TFGraph::end(GraphTest::graph(this as *mut GraphTest)),
                );
                t.live()
            });
            TypedExpectation_22::times_i32(
                MockSpec_3::internal_expected_at::<tuple<*mut Node>, function<*const __policy_storage, *mut Node>>(
                    MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                    380,
                    c"editor".as_ptr(),
                    c"Revisit(graph()->end())".as_ptr(),
                ),
                2,
            );
        }
        let r = CommonOperatorReducerTest::reduce_advanced_reducer_editor(
            this as *mut CommonOperatorReducerTest,
            editor as *mut AdvancedReducerEditor,
            ret_,
            BranchSemantics::JS,
            MachineOperatorBuilder::NO_FLAGS,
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
                            __data: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        382,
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        383,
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
                rt::temp!(t_5, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_9, Matcher<*mut Node>);
                rt::temp!(t_10, Matcher<*mut Node>);
                rt::temp!(t_11, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_11.p(), {
                    is_end_with_control1_matcher_and_control2_matcher(
                        t_10.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), ret_);
                            t.live()
                        },
                        {
                            is_return(
                                t_5.p(),
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_2.p(), vtrue);
                                    t_2.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_3.p(), etrue);
                                    t_3.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_4.p(), if_true);
                                    t_4.live()
                                },
                            );
                            t_5.live()
                        },
                        {
                            is_return(
                                t_9.p(),
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_6.p(), vfalse);
                                    t_6.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_7.p(), efalse);
                                    t_7.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_8.p(), if_false);
                                    t_8.live()
                                },
                            );
                            t_9.live()
                        },
                    );
                    t_10.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(
                    &raw mut gtest_ar,
                    t_11.live(),
                    c"graph()->end()".as_ptr(),
                    &TFGraph::end(GraphTest::graph(this as *mut GraphTest)),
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        385,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_RETURN_WITH_PHI_AND_EFFECT_PHI_AND_MERGE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_return_with_phi_and_effect_phi_and_merge_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_RETURN_WITH_PHI_AND_EFFECT_PHI_AND_MERGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReturnWithPhiAndEffectPhiAndMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    361,
                );
                t_2.live()
            },
            get_type_id_common_operator_reducer_test(),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                361,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                361,
            ),
            UniquePtrCommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest>>(TestFactoryImplVtable::<CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest>::new_common_operator_reducer_test_return_with_phi_and_effect_phi_and_merge_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorReducerTest::construct(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_REDUCER_TEST_RETURN_WITH_PHI_AND_EFFECT_PHI_AND_MERGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Return
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonOperatorReducerTest::destroy(this as *mut CommonOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest),
    pub setup: unsafe fn(
        *mut CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_RETURN_WITH_PHI_AND_EFFECT_PHI_AND_MERGE_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTestVtable {
        destroy: CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest {
    pub base: CommonOperatorReducerTest,
}

impl CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let cond = GraphTest::parameter(this as *mut GraphTest, 2);
        let branch = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::branch(
                GraphTest::common(this as *mut GraphTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            cond,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let if_true = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let etrue = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let vtrue1 = GraphTest::parameter(this as *mut GraphTest, 0);
        let vtrue2 = GraphTest::parameter(this as *mut GraphTest, 1);
        let if_false = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let efalse = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let vfalse1 = GraphTest::parameter(this as *mut GraphTest, 1);
        let vfalse2 = GraphTest::parameter(this as *mut GraphTest, 0);
        let merge = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
            if_true,
            if_false,
        );
        let ephi = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::effect_phi(GraphTest::common(this as *mut GraphTest), 2),
            etrue,
            efalse,
            merge,
        );
        let phi1 = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::phi(GraphTest::common(this as *mut GraphTest), MachineRepresentation::Tagged, 2),
            vtrue1,
            vfalse1,
            merge,
        );
        let phi2 = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::phi(GraphTest::common(this as *mut GraphTest), MachineRepresentation::Tagged, 2),
            vtrue2,
            vfalse2,
            merge,
        );
        let zero = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), 0),
        );
        let ret_ = TFGraph::new_node_node_node_node_15(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::return_(GraphTest::common(this as *mut GraphTest), 2),
            zero,
            phi1,
            phi2,
            ephi,
            merge,
        );
        TFGraph::set_end(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::end(GraphTest::common(this as *mut GraphTest), 1),
                ret_,
            ),
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        let r = CommonOperatorReducerTest::reduce_advanced_reducer_editor(
            this as *mut CommonOperatorReducerTest,
            editor as *mut AdvancedReducerEditor,
            ret_,
            BranchSemantics::JS,
            MachineOperatorBuilder::NO_FLAGS,
        );
        // For now a return with multiple return values should not be reduced.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!r.changed()),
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
                            __data: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        413,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!r.Changed()".as_ptr(),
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
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_MULTI_RETURN_WITH_PHI_AND_EFFECT_PHI_AND_MERGE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_multi_return_with_phi_and_effect_phi_and_merge_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_MULTI_RETURN_WITH_PHI_AND_EFFECT_PHI_AND_MERGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MultiReturnWithPhiAndEffectPhiAndMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    388,
                );
                t_2.live()
            },
            get_type_id_common_operator_reducer_test(),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                388,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                388,
            ),
            UniquePtrCommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest>>(TestFactoryImplVtable::<CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest>::new_common_operator_reducer_test_multi_return_with_phi_and_effect_phi_and_merge_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorReducerTest::construct(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_REDUCER_TEST_MULTI_RETURN_WITH_PHI_AND_EFFECT_PHI_AND_MERGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonOperatorReducerTest::destroy(this as *mut CommonOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest),
    pub setup: unsafe fn(
        *mut CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_MULTI_RETURN_WITH_PHI_AND_EFFECT_PHI_AND_MERGE_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTestVtable {
        destroy: CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// Select

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSelectWithSameThenAndElseTest {
    pub base: CommonOperatorReducerTest,
}

impl CommonOperatorReducerTestSelectWithSameThenAndElseTest {
    pub unsafe fn test_body(this: *mut Self) {
        let input = TFGraph::new_node_2(GraphTest::graph(this as *mut GraphTest), OP0.p());
        for hint in rt::values_in(BRANCH_HINTS.p()) {
            let mut hint_done = false;
            while !hint_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            422,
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
                        for rep in rt::values_in(MACHINE_REPRESENTATIONS.p()) {
                            let mut rep_done = false;
                            while !rep_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc"
                                                .as_ptr(),
                                            423,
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
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !rep_done {
                                        let r = CommonOperatorReducerTest::reduce(
                                            this as *mut CommonOperatorReducerTest,
                                            TFGraph::new_node_node_node_operator_3(
                                                GraphTest::graph(this as *mut GraphTest),
                                                CommonOperatorBuilder::select(
                                                    GraphTest::common(this as *mut GraphTest),
                                                    rep,
                                                    hint,
                                                    BranchSemantics::Unspecified,
                                                ),
                                                input,
                                                input,
                                                input,
                                            ),
                                            BranchSemantics::JS,
                                            MachineOperatorBuilder::NO_FLAGS,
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(), __size: 65, _of: std::marker::PhantomData }, 427, <basic_string<i8>>::to_string_view({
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
                                            EqHelper::compare::<*mut Node, *mut Node>(
                                                &raw mut gtest_ar,
                                                c"input".as_ptr(),
                                                c"r.replacement()".as_ptr(),
                                                &raw const input,
                                                &r.replacement(),
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(), 428, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        rep_done = true;
                                    }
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

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_SAME_THEN_AND_ELSE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_select_with_same_then_and_else_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_SAME_THEN_AND_ELSE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorReducerTestSelectWithSameThenAndElseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SelectWithSameThenAndElse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    420,
                );
                t_2.live()
            },
            get_type_id_common_operator_reducer_test(),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                420,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                420,
            ),
            UniquePtrCommonOperatorReducerTestSelectWithSameThenAndElseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorReducerTestSelectWithSameThenAndElseTest>>(TestFactoryImplVtable::<CommonOperatorReducerTestSelectWithSameThenAndElseTest>::new_common_operator_reducer_test_select_with_same_then_and_else_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTestSelectWithSameThenAndElseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorReducerTest::construct(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_SAME_THEN_AND_ELSE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Select
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonOperatorReducerTest::destroy(this as *mut CommonOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSelectWithSameThenAndElseTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestSelectWithSameThenAndElseTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestSelectWithSameThenAndElseTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestSelectWithSameThenAndElseTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestSelectWithSameThenAndElseTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestSelectWithSameThenAndElseTest),
    pub setup:
        unsafe fn(*mut CommonOperatorReducerTestSelectWithSameThenAndElseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_SAME_THEN_AND_ELSE_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestSelectWithSameThenAndElseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTestSelectWithSameThenAndElseTestVtable {
        destroy: CommonOperatorReducerTestSelectWithSameThenAndElseTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorReducerTestSelectWithSameThenAndElseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorReducerTestSelectWithSameThenAndElseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSelectWithInt32ZeroConstantTest {
    pub base: CommonOperatorReducerTest,
}

impl CommonOperatorReducerTestSelectWithInt32ZeroConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let p1 = GraphTest::parameter(this as *mut GraphTest, 1);
        let select = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::select(
                GraphTest::common(this as *mut GraphTest),
                MachineRepresentation::Tagged,
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            GraphTest::int32_constant(this as *mut GraphTest, 0),
            p0,
            p1,
        );
        let r = CommonOperatorReducerTest::reduce(
            this as *mut CommonOperatorReducerTest,
            select,
            BranchSemantics::Machine,
            MachineOperatorBuilder::NO_FLAGS,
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
                            __data: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        441,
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
                c"p1".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const p1,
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        442,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_INT32_ZERO_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_select_with_int32_zero_constant_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_INT32_ZERO_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorReducerTestSelectWithInt32ZeroConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SelectWithInt32ZeroConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    434,
                );
                t_2.live()
            },
            get_type_id_common_operator_reducer_test(),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                434,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                434,
            ),
            UniquePtrCommonOperatorReducerTestSelectWithInt32ZeroConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorReducerTestSelectWithInt32ZeroConstantTest>>(TestFactoryImplVtable::<CommonOperatorReducerTestSelectWithInt32ZeroConstantTest>::new_common_operator_reducer_test_select_with_int32_zero_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTestSelectWithInt32ZeroConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorReducerTest::construct(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_INT32_ZERO_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonOperatorReducerTest::destroy(this as *mut CommonOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSelectWithInt32ZeroConstantTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestSelectWithInt32ZeroConstantTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestSelectWithInt32ZeroConstantTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestSelectWithInt32ZeroConstantTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestSelectWithInt32ZeroConstantTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestSelectWithInt32ZeroConstantTest),
    pub setup:
        unsafe fn(*mut CommonOperatorReducerTestSelectWithInt32ZeroConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_INT32_ZERO_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestSelectWithInt32ZeroConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTestSelectWithInt32ZeroConstantTestVtable {
        destroy: CommonOperatorReducerTestSelectWithInt32ZeroConstantTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorReducerTestSelectWithInt32ZeroConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorReducerTestSelectWithInt32ZeroConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSelectWithInt32OneConstantTest {
    pub base: CommonOperatorReducerTest,
}

impl CommonOperatorReducerTestSelectWithInt32OneConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let p1 = GraphTest::parameter(this as *mut GraphTest, 1);
        let select = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::select(
                GraphTest::common(this as *mut GraphTest),
                MachineRepresentation::Tagged,
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            GraphTest::int32_constant(this as *mut GraphTest, 1),
            p0,
            p1,
        );
        let r = CommonOperatorReducerTest::reduce(
            this as *mut CommonOperatorReducerTest,
            select,
            BranchSemantics::Machine,
            MachineOperatorBuilder::NO_FLAGS,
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
                            __data: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        453,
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
                c"p0".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const p0,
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        454,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_INT32_ONE_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_select_with_int32_one_constant_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_INT32_ONE_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorReducerTestSelectWithInt32OneConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SelectWithInt32OneConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    446,
                );
                t_2.live()
            },
            get_type_id_common_operator_reducer_test(),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                446,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                446,
            ),
            UniquePtrCommonOperatorReducerTestSelectWithInt32OneConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorReducerTestSelectWithInt32OneConstantTest>>(TestFactoryImplVtable::<CommonOperatorReducerTestSelectWithInt32OneConstantTest>::new_common_operator_reducer_test_select_with_int32_one_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTestSelectWithInt32OneConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorReducerTest::construct(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_INT32_ONE_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonOperatorReducerTest::destroy(this as *mut CommonOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSelectWithInt32OneConstantTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestSelectWithInt32OneConstantTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestSelectWithInt32OneConstantTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestSelectWithInt32OneConstantTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestSelectWithInt32OneConstantTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestSelectWithInt32OneConstantTest),
    pub setup:
        unsafe fn(*mut CommonOperatorReducerTestSelectWithInt32OneConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_INT32_ONE_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestSelectWithInt32OneConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTestSelectWithInt32OneConstantTestVtable {
        destroy: CommonOperatorReducerTestSelectWithInt32OneConstantTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorReducerTestSelectWithInt32OneConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorReducerTestSelectWithInt32OneConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSelectWithFalseConstantTest {
    pub base: CommonOperatorReducerTest,
}

impl CommonOperatorReducerTestSelectWithFalseConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let p1 = GraphTest::parameter(this as *mut GraphTest, 1);
        let select = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::select(
                GraphTest::common(this as *mut GraphTest),
                MachineRepresentation::Tagged,
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            GraphTest::false_constant(this as *mut GraphTest),
            p0,
            p1,
        );
        let r = CommonOperatorReducerTest::reduce(
            this as *mut CommonOperatorReducerTest,
            select,
            BranchSemantics::JS,
            MachineOperatorBuilder::NO_FLAGS,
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
                            __data: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        465,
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
                c"p1".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const p1,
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        466,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_FALSE_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_select_with_false_constant_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_FALSE_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorReducerTestSelectWithFalseConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SelectWithFalseConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    458,
                );
                t_2.live()
            },
            get_type_id_common_operator_reducer_test(),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                458,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                458,
            ),
            UniquePtrCommonOperatorReducerTestSelectWithFalseConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorReducerTestSelectWithFalseConstantTest>>(TestFactoryImplVtable::<CommonOperatorReducerTestSelectWithFalseConstantTest>::new_common_operator_reducer_test_select_with_false_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTestSelectWithFalseConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorReducerTest::construct(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_FALSE_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonOperatorReducerTest::destroy(this as *mut CommonOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSelectWithFalseConstantTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestSelectWithFalseConstantTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestSelectWithFalseConstantTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestSelectWithFalseConstantTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestSelectWithFalseConstantTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestSelectWithFalseConstantTest),
    pub setup:
        unsafe fn(*mut CommonOperatorReducerTestSelectWithFalseConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_FALSE_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestSelectWithFalseConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTestSelectWithFalseConstantTestVtable {
        destroy: CommonOperatorReducerTestSelectWithFalseConstantTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorReducerTestSelectWithFalseConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorReducerTestSelectWithFalseConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSelectWithTrueConstantTest {
    pub base: CommonOperatorReducerTest,
}

impl CommonOperatorReducerTestSelectWithTrueConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let p1 = GraphTest::parameter(this as *mut GraphTest, 1);
        let select = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::select(
                GraphTest::common(this as *mut GraphTest),
                MachineRepresentation::Tagged,
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            GraphTest::true_constant(this as *mut GraphTest),
            p0,
            p1,
        );
        let r = CommonOperatorReducerTest::reduce(
            this as *mut CommonOperatorReducerTest,
            select,
            BranchSemantics::JS,
            MachineOperatorBuilder::NO_FLAGS,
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
                            __data: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        476,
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
                c"p0".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const p0,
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        477,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_TRUE_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_select_with_true_constant_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_TRUE_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorReducerTestSelectWithTrueConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SelectWithTrueConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    470,
                );
                t_2.live()
            },
            get_type_id_common_operator_reducer_test(),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                470,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                470,
            ),
            UniquePtrCommonOperatorReducerTestSelectWithTrueConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorReducerTestSelectWithTrueConstantTest>>(TestFactoryImplVtable::<CommonOperatorReducerTestSelectWithTrueConstantTest>::new_common_operator_reducer_test_select_with_true_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTestSelectWithTrueConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorReducerTest::construct(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_TRUE_CONSTANT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonOperatorReducerTest::destroy(this as *mut CommonOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSelectWithTrueConstantTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestSelectWithTrueConstantTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestSelectWithTrueConstantTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestSelectWithTrueConstantTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestSelectWithTrueConstantTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestSelectWithTrueConstantTest),
    pub setup:
        unsafe fn(*mut CommonOperatorReducerTestSelectWithTrueConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_TRUE_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestSelectWithTrueConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTestSelectWithTrueConstantTestVtable {
        destroy: CommonOperatorReducerTestSelectWithTrueConstantTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorReducerTestSelectWithTrueConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorReducerTestSelectWithTrueConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSelectToFloat32AbsTest {
    pub base: CommonOperatorReducerTest,
}

impl CommonOperatorReducerTestSelectToFloat32AbsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let c0 = GraphTest::float32_constant(this as *mut GraphTest, 0.0f64 as f32);
        let check = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::float32_less_than(CommonOperatorReducerTest::machine(
                this as *mut CommonOperatorReducerTest,
            )),
            c0,
            p0,
        );
        let select = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::select(
                GraphTest::common(this as *mut GraphTest),
                MachineRepresentation::Float32,
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            check,
            p0,
            TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                MachineOperatorBuilder::float32_sub(CommonOperatorReducerTest::machine(
                    this as *mut CommonOperatorReducerTest,
                )),
                c0,
                p0,
            ),
        );
        let r = CommonOperatorReducerTest::reduce(
            this as *mut CommonOperatorReducerTest,
            select,
            BranchSemantics::Machine,
            MachineOperatorBuilder::NO_FLAGS,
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
                            __data: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        489,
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
                    is_float32_abs(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), p0);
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        490,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_TO_FLOAT32_ABS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_select_to_float32_abs_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_SELECT_TO_FLOAT32_ABS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorReducerTestSelectToFloat32AbsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SelectToFloat32Abs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            get_type_id_common_operator_reducer_test(),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrCommonOperatorReducerTestSelectToFloat32AbsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorReducerTestSelectToFloat32AbsTest>>(TestFactoryImplVtable::<CommonOperatorReducerTestSelectToFloat32AbsTest>::new_common_operator_reducer_test_select_to_float32_abs_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTestSelectToFloat32AbsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorReducerTest::construct(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_REDUCER_TEST_SELECT_TO_FLOAT32_ABS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonOperatorReducerTest::destroy(this as *mut CommonOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSelectToFloat32AbsTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestSelectToFloat32AbsTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestSelectToFloat32AbsTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestSelectToFloat32AbsTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestSelectToFloat32AbsTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestSelectToFloat32AbsTest),
    pub setup: unsafe fn(*mut CommonOperatorReducerTestSelectToFloat32AbsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_TO_FLOAT32_ABS_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestSelectToFloat32AbsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTestSelectToFloat32AbsTestVtable {
        destroy: CommonOperatorReducerTestSelectToFloat32AbsTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorReducerTestSelectToFloat32AbsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorReducerTestSelectToFloat32AbsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSelectToFloat64AbsTest {
    pub base: CommonOperatorReducerTest,
}

impl CommonOperatorReducerTestSelectToFloat64AbsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let c0 = GraphTest::float64_constant(this as *mut GraphTest, 0.0);
        let check = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::float64_less_than(CommonOperatorReducerTest::machine(
                this as *mut CommonOperatorReducerTest,
            )),
            c0,
            p0,
        );
        let select = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::select(
                GraphTest::common(this as *mut GraphTest),
                MachineRepresentation::Float64,
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            check,
            p0,
            TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                MachineOperatorBuilder::float64_sub(CommonOperatorReducerTest::machine(
                    this as *mut CommonOperatorReducerTest,
                )),
                c0,
                p0,
            ),
        );
        let r = CommonOperatorReducerTest::reduce(
            this as *mut CommonOperatorReducerTest,
            select,
            BranchSemantics::Machine,
            MachineOperatorBuilder::NO_FLAGS,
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
                            __data: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        502,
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
                    is_float64_abs(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), p0);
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        503,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_TO_FLOAT64_ABS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_select_to_float64_abs_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_SELECT_TO_FLOAT64_ABS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorReducerTestSelectToFloat64AbsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SelectToFloat64Abs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    494,
                );
                t_2.live()
            },
            get_type_id_common_operator_reducer_test(),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                494,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                494,
            ),
            UniquePtrCommonOperatorReducerTestSelectToFloat64AbsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorReducerTestSelectToFloat64AbsTest>>(TestFactoryImplVtable::<CommonOperatorReducerTestSelectToFloat64AbsTest>::new_common_operator_reducer_test_select_to_float64_abs_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTestSelectToFloat64AbsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorReducerTest::construct(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_REDUCER_TEST_SELECT_TO_FLOAT64_ABS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonOperatorReducerTest::destroy(this as *mut CommonOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSelectToFloat64AbsTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestSelectToFloat64AbsTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestSelectToFloat64AbsTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestSelectToFloat64AbsTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestSelectToFloat64AbsTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestSelectToFloat64AbsTest),
    pub setup: unsafe fn(*mut CommonOperatorReducerTestSelectToFloat64AbsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_TO_FLOAT64_ABS_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestSelectToFloat64AbsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTestSelectToFloat64AbsTestVtable {
        destroy: CommonOperatorReducerTestSelectToFloat64AbsTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorReducerTestSelectToFloat64AbsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorReducerTestSelectToFloat64AbsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// Switch

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest {
    pub base: CommonOperatorReducerTest,
}

impl CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest {
    pub unsafe fn test_body(this: *mut Self) {
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let sw = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::switch(GraphTest::common(this as *mut GraphTest), 2),
            GraphTest::int32_constant(this as *mut GraphTest, 1),
            control,
        );
        let if_1 = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_value(GraphTest::common(this as *mut GraphTest), 1, 0, BranchHint::None),
            sw,
        );
        TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_default(GraphTest::common(this as *mut GraphTest), BranchHint::None),
            sw,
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
                    <Matcher<*mut Node>>::construct_from_value(t.p(), if_1);
                    t.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_value(t_2.p(), control);
                    t_2.live()
                },
            );
            MockSpec::<TupleNodePtrMatcher>::internal_expected_at::<tuple_2<*mut Node, *mut Node>, function_111>(
                MockSpec::<TupleNodePtrMatcher>::call(
                    t_3.live(),
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                517,
                c"editor".as_ptr(),
                c"Replace(if_1, control)".as_ptr(),
            );
        }
        let r = CommonOperatorReducerTest::reduce_advanced_reducer_editor(
            this as *mut CommonOperatorReducerTest,
            editor as *mut AdvancedReducerEditor,
            sw,
            BranchSemantics::Machine,
            MachineOperatorBuilder::NO_FLAGS,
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
                            __data: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        519,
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        520,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_SWITCH_INPUT_MATCHES_CASE_WITH_DEFAULT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_switch_input_matches_case_with_default_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_SWITCH_INPUT_MATCHES_CASE_WITH_DEFAULT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SwitchInputMatchesCaseWithDefault".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    509,
                );
                t_2.live()
            },
            get_type_id_common_operator_reducer_test(),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                509,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                509,
            ),
            UniquePtrCommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest>>(TestFactoryImplVtable::<CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest>::new_common_operator_reducer_test_switch_input_matches_case_with_default_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorReducerTest::construct(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_REDUCER_TEST_SWITCH_INPUT_MATCHES_CASE_WITH_DEFAULT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Switch
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonOperatorReducerTest::destroy(this as *mut CommonOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest),
    pub setup: unsafe fn(
        *mut CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_SWITCH_INPUT_MATCHES_CASE_WITH_DEFAULT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTestVtable {
        destroy: CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest {
    pub base: CommonOperatorReducerTest,
}

impl CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest {
    pub unsafe fn test_body(this: *mut Self) {
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let sw = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::switch(GraphTest::common(this as *mut GraphTest), 2),
            GraphTest::int32_constant(this as *mut GraphTest, 0),
            control,
        );
        TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_value(GraphTest::common(this as *mut GraphTest), 1, 0, BranchHint::None),
            sw,
        );
        let if_default = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_default(GraphTest::common(this as *mut GraphTest), BranchHint::None),
            sw,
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
                    <Matcher<*mut Node>>::construct_from_value(t.p(), if_default);
                    t.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_value(t_2.p(), control);
                    t_2.live()
                },
            );
            MockSpec::<TupleNodePtrMatcher>::internal_expected_at::<tuple_2<*mut Node, *mut Node>, function_111>(
                MockSpec::<TupleNodePtrMatcher>::call(
                    t_3.live(),
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                531,
                c"editor".as_ptr(),
                c"Replace(if_default, control)".as_ptr(),
            );
        }
        let r = CommonOperatorReducerTest::reduce_advanced_reducer_editor(
            this as *mut CommonOperatorReducerTest,
            editor as *mut AdvancedReducerEditor,
            sw,
            BranchSemantics::Machine,
            MachineOperatorBuilder::NO_FLAGS,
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
                            __data: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        533,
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        534,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_SWITCH_INPUT_MATCHES_DEFAULT_WITH_CASE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_switch_input_matches_default_with_case_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_SWITCH_INPUT_MATCHES_DEFAULT_WITH_CASE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SwitchInputMatchesDefaultWithCase".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    523,
                );
                t_2.live()
            },
            get_type_id_common_operator_reducer_test(),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                523,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                523,
            ),
            UniquePtrCommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest>>(TestFactoryImplVtable::<CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest>::new_common_operator_reducer_test_switch_input_matches_default_with_case_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorReducerTest::construct(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_REDUCER_TEST_SWITCH_INPUT_MATCHES_DEFAULT_WITH_CASE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonOperatorReducerTest::destroy(this as *mut CommonOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest),
    pub setup: unsafe fn(
        *mut CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_SWITCH_INPUT_MATCHES_DEFAULT_WITH_CASE_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTestVtable {
        destroy: CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest {
    pub base: CommonOperatorReducerTest,
}

impl CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest {
    pub unsafe fn test_body(this: *mut Self) {
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let sw = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::switch(GraphTest::common(this as *mut GraphTest), 3),
            GraphTest::int32_constant(this as *mut GraphTest, 0),
            control,
        );
        let if_0 = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_value(GraphTest::common(this as *mut GraphTest), 0, 0, BranchHint::None),
            sw,
        );
        TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_value(GraphTest::common(this as *mut GraphTest), 1, 0, BranchHint::None),
            sw,
        );
        TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_default(GraphTest::common(this as *mut GraphTest), BranchHint::None),
            sw,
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
                    <Matcher<*mut Node>>::construct_from_value(t.p(), if_0);
                    t.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_value(t_2.p(), control);
                    t_2.live()
                },
            );
            MockSpec::<TupleNodePtrMatcher>::internal_expected_at::<tuple_2<*mut Node, *mut Node>, function_111>(
                MockSpec::<TupleNodePtrMatcher>::call(
                    t_3.live(),
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                546,
                c"editor".as_ptr(),
                c"Replace(if_0, control)".as_ptr(),
            );
        }
        let r = CommonOperatorReducerTest::reduce_advanced_reducer_editor(
            this as *mut CommonOperatorReducerTest,
            editor as *mut AdvancedReducerEditor,
            sw,
            BranchSemantics::Machine,
            MachineOperatorBuilder::NO_FLAGS,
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
                            __data: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        548,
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        549,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_SWITCH_INPUT_MATCHES_CASE_EXTRA_CASE_WITH_DEFAULT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_switch_input_matches_case_extra_case_with_default_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_SWITCH_INPUT_MATCHES_CASE_EXTRA_CASE_WITH_DEFAULT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SwitchInputMatchesCaseExtraCaseWithDefault".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    537,
                );
                t_2.live()
            },
            get_type_id_common_operator_reducer_test(),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                537,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                537,
            ),
            UniquePtrCommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest>>(TestFactoryImplVtable::<CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest>::new_common_operator_reducer_test_switch_input_matches_case_extra_case_with_default_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CommonOperatorReducerTest::construct(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const COMMON_OPERATOR_REDUCER_TEST_SWITCH_INPUT_MATCHES_CASE_EXTRA_CASE_WITH_DEFAULT_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonOperatorReducerTest::destroy(this as *mut CommonOperatorReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest),
    pub setup: unsafe fn(
        *mut CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_SWITCH_INPUT_MATCHES_CASE_EXTRA_CASE_WITH_DEFAULT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTestVtable {
        destroy: CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest::destroy,
        delete: |p0| unsafe {
            CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
