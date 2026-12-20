// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/redundancy-elimination-unittest.cc

use crate::lib::memory::{
    UniquePtrRedundancyEliminationTestCheckBoundsTest,
    UniquePtrRedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest,
    UniquePtrRedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest,
    UniquePtrRedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest,
    UniquePtrRedundancyEliminationTestCheckReceiverTest,
    UniquePtrRedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest,
    UniquePtrRedundancyEliminationTestCheckSymbolTest, UniquePtrRedundancyEliminationTestCheckedFloat64ToInt32Test,
    UniquePtrRedundancyEliminationTestCheckedFloat64ToInt64Test,
    UniquePtrRedundancyEliminationTestCheckedInt32ToTaggedSignedTest,
    UniquePtrRedundancyEliminationTestCheckedInt64ToInt32Test,
    UniquePtrRedundancyEliminationTestCheckedInt64ToTaggedSignedTest,
    UniquePtrRedundancyEliminationTestCheckedTaggedSignedToInt32Test,
    UniquePtrRedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test,
    UniquePtrRedundancyEliminationTestCheckedTaggedToFloat64Test,
    UniquePtrRedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test,
    UniquePtrRedundancyEliminationTestCheckedTaggedToInt32Test,
    UniquePtrRedundancyEliminationTestCheckedTaggedToInt64Test,
    UniquePtrRedundancyEliminationTestCheckedTaggedToTaggedPointerTest,
    UniquePtrRedundancyEliminationTestCheckedTaggedToTaggedSignedTest,
    UniquePtrRedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test,
    UniquePtrRedundancyEliminationTestCheckedTruncateTaggedToWord32Test,
    UniquePtrRedundancyEliminationTestCheckedUint32BoundsTest,
    UniquePtrRedundancyEliminationTestCheckedUint32ToInt32Test,
    UniquePtrRedundancyEliminationTestCheckedUint32ToTaggedSignedTest,
    UniquePtrRedundancyEliminationTestCheckedUint64BoundsTest,
    UniquePtrRedundancyEliminationTestCheckedUint64ToInt32Test,
    UniquePtrRedundancyEliminationTestCheckedUint64ToTaggedSignedTest,
    UniquePtrRedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest,
    UniquePtrRedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorFeedbackSource;
use crate::src::base::flags::{Flags, FlagsBytecodeGraphBuilderFlag};
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::CheckForMinusZeroMode;
use crate::src::compiler::graph_reducer::{AdvancedReducerEditor, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::redundancy_elimination::RedundancyElimination;
use crate::src::compiler::simplified_operator::{CheckTaggedInputMode, NumberOperationHint, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_typer::{Typer, TyperFlag};
use crate::src::compiler::turbofan_types::Type;
use crate::src::objects::feedback_vector::{FeedbackVector, FeedbackVectorSpec};
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::{
    is_speculative_number_add, is_speculative_number_equal, is_speculative_number_less_than,
    is_speculative_number_less_than_or_equal, is_speculative_number_subtract, is_speculative_small_integer_add,
    is_speculative_small_integer_subtract, is_speculative_to_number,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_redundancy_elimination_test;
use crate::test_::unittests::test_utils::{WithInternalIsolateMixinTestWithContext, WithZoneMixin};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AnythingMatcher, MatcherCastImplNodePtrMatcherNode, PredicateFormatterFromMatcher, __STATIC,
    make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_nice_strict::NiceMock;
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
pub struct RedundancyEliminationTest {
    pub base: GraphTest,
    pub editor: NiceMock,
    pub vector_slot_pairs: VectorFeedbackSource,
    pub feedback2: FeedbackSource,
    pub javascript: JSOperatorBuilder,
    pub simplified: SimplifiedOperatorBuilder,
    pub machine: MachineOperatorBuilder,
    pub jsgraph: JSGraph,
    pub reducer: RedundancyElimination,
}

impl RedundancyEliminationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self, num_parameters: i32) {
        GraphTest::construct(this as *mut GraphTest, num_parameters);
        *(this as *mut *const rt::Table) = &raw const REDUNDANCY_ELIMINATION_TEST_VTABLE.0.0.slots as *const rt::Table;
        NiceMock::construct(&raw mut (*this).editor);
        (*this).vector_slot_pairs = VectorFeedbackSource::new();
        (*this).feedback2 = FeedbackSource::new();
        JSOperatorBuilder::construct(
            &raw mut (*this).javascript,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        SimplifiedOperatorBuilder::construct(
            &raw mut (*this).simplified,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        MachineOperatorBuilder::construct(
            &raw mut (*this).machine,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::NO_FLAGS,
            AlignmentRequirements::full_unaligned_access_support(),
        );
        JSGraph::construct(
            &raw mut (*this).jsgraph,
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            &raw mut (*this).javascript,
            &raw mut (*this).simplified,
            &raw mut (*this).machine,
        );
        RedundancyElimination::construct(
            &raw mut (*this).reducer,
            &raw mut (*this).editor as *mut AdvancedReducerEditor,
            &raw mut (*this).jsgraph,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        // Initialize the {reducer} state for the Start node.
        RedundancyElimination::reduce(
            &raw mut (*this).reducer,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        // Create a feedback vector with two CALL_IC slots.
        rt::local!(
            spec_ = FeedbackVectorSpec::construct(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
            ))
        );
        let slot1 = FeedbackVectorSpec::add_call_ic_slot(spec_);
        let slot2 = FeedbackVectorSpec::add_call_ic_slot(spec_);
        let feedback_vector = FeedbackVector::new_for_testing(
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            spec_,
        );
        VectorFeedbackSource::push_back_move_move(&raw mut (*this).vector_slot_pairs, FeedbackSource::new());
        {
            rt::local!(t = FeedbackSource::construct(feedback_vector, slot1));
            VectorFeedbackSource::push_back_move_move(&raw mut (*this).vector_slot_pairs, *t);
        }
        {
            rt::local!(t = FeedbackSource::construct(feedback_vector, slot2));
            VectorFeedbackSource::push_back_move_move(&raw mut (*this).vector_slot_pairs, *t);
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const REDUNDANCY_ELIMINATION_TEST_VTABLE.0.0.slots as *const rt::Table;
        RedundancyElimination::destroy(&raw mut (*this).reducer);
        JSGraph::destroy(&raw mut (*this).jsgraph);
        VectorFeedbackSource::destroy(&raw mut (*this).vector_slot_pairs);
        NiceMock::destroy(&raw mut (*this).editor);
        GraphTest::destroy(this as *mut GraphTest);
    }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        RedundancyElimination::reduce(&raw mut (*this).reducer, node)
    }

    #[inline]
    pub unsafe fn vector_slot_pairs(this: *const Self) -> *const VectorFeedbackSource {
        &raw const (*this).vector_slot_pairs
    }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder { &raw mut (*this).simplified }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTest),
    pub setup: unsafe fn(*mut RedundancyEliminationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_VTABLE: rt::Const<(rt::VTable<RedundancyEliminationTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RedundancyEliminationTestVtable {
            destroy: RedundancyEliminationTest::destroy,
            delete: |p0| unsafe {
                RedundancyEliminationTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub static CHECK_FOR_MINUS_ZERO_MODES: rt::Const<[CheckForMinusZeroMode; 2]> =
    rt::Const::new([CheckForMinusZeroMode::CheckForMinusZero, CheckForMinusZeroMode::DontCheckForMinusZero]);

pub static CHECK_TAGGED_INPUT_MODES: rt::Const<[CheckTaggedInputMode; 2]> =
    rt::Const::new([CheckTaggedInputMode::Number, CheckTaggedInputMode::NumberOrOddball]);

pub static NUMBER_OPERATION_HINTS: rt::Const<[NumberOperationHint; 4]> = rt::Const::new([
    NumberOperationHint::SignedSmall,
    NumberOperationHint::SignedSmallInputs,
    NumberOperationHint::Number,
    NumberOperationHint::NumberOrOddball,
]);

// -----------------------------------------------------------------------------
// CheckBounds

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckBoundsTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckBoundsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            89,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            90,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        let index = GraphTest::parameter(this as *mut GraphTest, 0);
                                        let length = GraphTest::parameter(this as *mut GraphTest, 1);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::check_bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                            ),
                                            index,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 99, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 100, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::check_bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                            ),
                                            index,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 105, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 106, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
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
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckBoundsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    88,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                88,
            ),
            UniquePtrRedundancyEliminationTestCheckBoundsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestCheckBoundsTest>>(TestFactoryImplVtable::<RedundancyEliminationTestCheckBoundsTest>::new_redundancy_elimination_test_check_bounds_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckBoundsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_CHECK_BOUNDS_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckBounds
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckBoundsTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckBoundsTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckBoundsTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckBoundsTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckBoundsTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckBoundsTest),
    pub setup: unsafe fn(*mut RedundancyEliminationTestCheckBoundsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECK_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestCheckBoundsTestVtable {
        destroy: RedundancyEliminationTestCheckBoundsTest::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestCheckBoundsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestCheckBoundsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// CheckNumber

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            115,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            116,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        let value = GraphTest::parameter(this as *mut GraphTest, 0);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_operator_3(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::check_smi(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 124, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 125, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_operator_3(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::check_number(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 130, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 131, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECK_NUMBER_SUBSUMED_BY_CHECK_SMI_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_check_number_subsumed_by_check_smi_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECK_NUMBER_SUBSUMED_BY_CHECK_SMI_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckNumberSubsumedByCheckSmi".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    114,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                114,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                114,
            ),
            UniquePtrRedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest>,
                >(TestFactoryImplVtable::<
                    RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest,
                >::new_redundancy_elimination_test_check_number_subsumed_by_check_smi_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_CHECK_NUMBER_SUBSUMED_BY_CHECK_SMI_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckNumber
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECK_NUMBER_SUBSUMED_BY_CHECK_SMI_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTestVtable {
        destroy: RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestCheckNumberSubsumedByCheckSmiTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// check_receiver

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckReceiverTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckReceiverTest {
    pub unsafe fn test_body(this: *mut Self) {
        let value = GraphTest::parameter(this as *mut GraphTest, 0);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        effect = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::check_receiver(RedundancyEliminationTest::simplified(
                this as *mut RedundancyEliminationTest,
            )),
            value,
            effect,
            control,
        );
        let check1 = effect;
        let r1 = RedundancyEliminationTest::reduce(this as *mut RedundancyEliminationTest, check1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                            __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        147,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r1.Changed()".as_ptr(),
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
                c"r1.replacement()".as_ptr(),
                c"check1".as_ptr(),
                &r1.replacement(),
                &raw const check1,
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
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                        148,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        effect = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::check_receiver(RedundancyEliminationTest::simplified(
                this as *mut RedundancyEliminationTest,
            )),
            value,
            effect,
            control,
        );
        let check2 = effect;
        let r2 = RedundancyEliminationTest::reduce(this as *mut RedundancyEliminationTest, check2);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                            __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        153,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r2.Changed()".as_ptr(),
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
                c"r2.replacement()".as_ptr(),
                c"check1".as_ptr(),
                &r2.replacement(),
                &raw const check1,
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
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECK_RECEIVER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_check_receiver_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECK_RECEIVER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckReceiverTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckReceiver".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    139,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                139,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                139,
            ),
            UniquePtrRedundancyEliminationTestCheckReceiverTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestCheckReceiverTest>>(TestFactoryImplVtable::<RedundancyEliminationTestCheckReceiverTest>::new_redundancy_elimination_test_check_receiver_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckReceiverTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_CHECK_RECEIVER_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // check_receiver
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckReceiverTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckReceiverTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckReceiverTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckReceiverTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckReceiverTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckReceiverTest),
    pub setup: unsafe fn(*mut RedundancyEliminationTestCheckReceiverTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECK_RECEIVER_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckReceiverTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestCheckReceiverTestVtable {
        destroy: RedundancyEliminationTestCheckReceiverTest::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestCheckReceiverTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestCheckReceiverTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// check_receiver_or_null_or_undefined

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let value = GraphTest::parameter(this as *mut GraphTest, 0);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        effect = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::check_receiver_or_null_or_undefined(RedundancyEliminationTest::simplified(
                this as *mut RedundancyEliminationTest,
            )),
            value,
            effect,
            control,
        );
        let check1 = effect;
        let r1 = RedundancyEliminationTest::reduce(this as *mut RedundancyEliminationTest, check1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                            __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        168,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r1.Changed()".as_ptr(),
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
                c"r1.replacement()".as_ptr(),
                c"check1".as_ptr(),
                &r1.replacement(),
                &raw const check1,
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
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                        169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        effect = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::check_receiver_or_null_or_undefined(RedundancyEliminationTest::simplified(
                this as *mut RedundancyEliminationTest,
            )),
            value,
            effect,
            control,
        );
        let check2 = effect;
        let r2 = RedundancyEliminationTest::reduce(this as *mut RedundancyEliminationTest, check2);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                            __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        174,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r2.Changed()".as_ptr(),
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
                c"r2.replacement()".as_ptr(),
                c"check1".as_ptr(),
                &r2.replacement(),
                &raw const check1,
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
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                        175,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECK_RECEIVER_OR_NULL_OR_UNDEFINED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_check_receiver_or_null_or_undefined_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECK_RECEIVER_OR_NULL_OR_UNDEFINED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckReceiverOrNullOrUndefined".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    160,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                160,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                160,
            ),
            UniquePtrRedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest>,
                >(TestFactoryImplVtable::<
                    RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest,
                >::new_redundancy_elimination_test_check_receiver_or_null_or_undefined_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_CHECK_RECEIVER_OR_NULL_OR_UNDEFINED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // check_receiver_or_null_or_undefined
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECK_RECEIVER_OR_NULL_OR_UNDEFINED_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTestVtable {
        destroy: RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestCheckReceiverOrNullOrUndefinedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest {
    pub unsafe fn test_body(this: *mut Self) {
        let value = GraphTest::parameter(this as *mut GraphTest, 0);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        effect = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::check_receiver(RedundancyEliminationTest::simplified(
                this as *mut RedundancyEliminationTest,
            )),
            value,
            effect,
            control,
        );
        let check1 = effect;
        let r1 = RedundancyEliminationTest::reduce(this as *mut RedundancyEliminationTest, check1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                            __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        187,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r1.Changed()".as_ptr(),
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
                c"r1.replacement()".as_ptr(),
                c"check1".as_ptr(),
                &r1.replacement(),
                &raw const check1,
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
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                        188,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        effect = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::check_receiver_or_null_or_undefined(RedundancyEliminationTest::simplified(
                this as *mut RedundancyEliminationTest,
            )),
            value,
            effect,
            control,
        );
        let check2 = effect;
        let r2 = RedundancyEliminationTest::reduce(this as *mut RedundancyEliminationTest, check2);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                            __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        193,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r2.Changed()".as_ptr(),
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
                c"r2.replacement()".as_ptr(),
                c"check1".as_ptr(),
                &r2.replacement(),
                &raw const check1,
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
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECK_RECEIVER_OR_NULL_OR_UNDEFINED_SUBSUMED_BY_CHECK_RECEIVER_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_check_receiver_or_null_or_undefined_subsumed_by_check_receiver_test_test_info()
 {
    *REDUNDANCY_ELIMINATION_TEST_CHECK_RECEIVER_OR_NULL_OR_UNDEFINED_SUBSUMED_BY_CHECK_RECEIVER_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckReceiverOrNullOrUndefinedSubsumedByCheckReceiver".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    179,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                179,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                179,
            ),
            UniquePtrRedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest>>(TestFactoryImplVtable::<RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest>::new_redundancy_elimination_test_check_receiver_or_null_or_undefined_subsumed_by_check_receiver_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) = &raw const REDUNDANCY_ELIMINATION_TEST_CHECK_RECEIVER_OR_NULL_OR_UNDEFINED_SUBSUMED_BY_CHECK_RECEIVER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECK_RECEIVER_OR_NULL_OR_UNDEFINED_SUBSUMED_BY_CHECK_RECEIVER_TEST_VTABLE:
    rt::Const<(rt::VTable<RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTestVtable {
            destroy: RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest::destroy,
            delete: |p0| unsafe {
                RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RedundancyEliminationTestCheckReceiverOrNullOrUndefinedSubsumedByCheckReceiverTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

// -----------------------------------------------------------------------------
// CheckString

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback_done = false;
            while !feedback_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            202,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<9>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback_done {
                        let value = GraphTest::parameter(this as *mut GraphTest, 0);
                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                        effect = TFGraph::new_node_node_node_operator_3(
                            GraphTest::graph(this as *mut GraphTest),
                            SimplifiedOperatorBuilder::check_internalized_string(
                                RedundancyEliminationTest::simplified(this as *mut RedundancyEliminationTest),
                            ),
                            value,
                            effect,
                            control,
                        );
                        let check1 = effect;
                        let r1 = RedundancyEliminationTest::reduce(this as *mut RedundancyEliminationTest, check1);
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                            __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            __size: 64,
                                            _of: std::marker::PhantomData,
                                        },
                                        210,
                                        <basic_string<i8>>::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_2.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"r1.Changed()".as_ptr(),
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
                                c"r1.replacement()".as_ptr(),
                                c"check1".as_ptr(),
                                &r1.replacement(),
                                &raw const check1,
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
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                                        211,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        effect = TFGraph::new_node_node_node_operator_3(
                            GraphTest::graph(this as *mut GraphTest),
                            SimplifiedOperatorBuilder::check_string(
                                RedundancyEliminationTest::simplified(this as *mut RedundancyEliminationTest),
                                &raw const feedback,
                            ),
                            value,
                            effect,
                            control,
                        );
                        let check2 = effect;
                        let r2 = RedundancyEliminationTest::reduce(this as *mut RedundancyEliminationTest, check2);
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                            __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            __size: 64,
                                            _of: std::marker::PhantomData,
                                        },
                                        216,
                                        <basic_string<i8>>::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_2.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"r2.Changed()".as_ptr(),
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
                                c"r2.replacement()".as_ptr(),
                                c"check1".as_ptr(),
                                &r2.replacement(),
                                &raw const check1,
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
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                                        217,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        feedback_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECK_STRING_SUBSUMED_BY_CHECK_INTERNALIZED_STRING_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_check_string_subsumed_by_check_internalized_string_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECK_STRING_SUBSUMED_BY_CHECK_INTERNALIZED_STRING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckStringSubsumedByCheckInternalizedString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    201,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                201,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                201,
            ),
            UniquePtrRedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest,
                        >::new_redundancy_elimination_test_check_string_subsumed_by_check_internalized_string_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_CHECK_STRING_SUBSUMED_BY_CHECK_INTERNALIZED_STRING_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckString
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECK_STRING_SUBSUMED_BY_CHECK_INTERNALIZED_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTestVtable {
        destroy: RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestCheckStringSubsumedByCheckInternalizedStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// CheckSymbol

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckSymbolTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckSymbolTest {
    pub unsafe fn test_body(this: *mut Self) {
        let value = GraphTest::parameter(this as *mut GraphTest, 0);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        effect = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::check_symbol(RedundancyEliminationTest::simplified(
                this as *mut RedundancyEliminationTest,
            )),
            value,
            effect,
            control,
        );
        let check1 = effect;
        let r1 = RedundancyEliminationTest::reduce(this as *mut RedundancyEliminationTest, check1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                            __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        232,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r1.Changed()".as_ptr(),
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
                c"r1.replacement()".as_ptr(),
                c"check1".as_ptr(),
                &r1.replacement(),
                &raw const check1,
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
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                        233,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        effect = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::check_symbol(RedundancyEliminationTest::simplified(
                this as *mut RedundancyEliminationTest,
            )),
            value,
            effect,
            control,
        );
        let check2 = effect;
        let r2 = RedundancyEliminationTest::reduce(this as *mut RedundancyEliminationTest, check2);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                            __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        238,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r2.Changed()".as_ptr(),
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
                c"r2.replacement()".as_ptr(),
                c"check1".as_ptr(),
                &r2.replacement(),
                &raw const check1,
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
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECK_SYMBOL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_check_symbol_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECK_SYMBOL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckSymbolTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckSymbol".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    224,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                224,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                224,
            ),
            UniquePtrRedundancyEliminationTestCheckSymbolTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestCheckSymbolTest>>(TestFactoryImplVtable::<RedundancyEliminationTestCheckSymbolTest>::new_redundancy_elimination_test_check_symbol_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckSymbolTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_CHECK_SYMBOL_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckSymbol
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckSymbolTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckSymbolTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckSymbolTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckSymbolTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckSymbolTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckSymbolTest),
    pub setup: unsafe fn(*mut RedundancyEliminationTestCheckSymbolTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECK_SYMBOL_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckSymbolTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestCheckSymbolTestVtable {
        destroy: RedundancyEliminationTestCheckSymbolTest::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestCheckSymbolTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestCheckSymbolTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// CheckedFloat64ToInt32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedFloat64ToInt32Test {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckedFloat64ToInt32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            246,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            247,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        for mode in rt::values_in(CHECK_FOR_MINUS_ZERO_MODES.p()) {
                                            let mut mode_done = false;
                                            while !mode_done {
                                                {
                                                    rt::local!(gtest_trace_3, ScopedTrace);
                                                    {
                                                        rt::temp!(t, Message);
                                                        ScopedTrace::construct_message(gtest_trace_3, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 248, Message::shl_3::<CheckForMinusZeroMode>(Message::shl_i8_array::<4>(Message::shl_i8_array::<5>({
                                                            Message::construct(t.p());
                                                            t.live()
                                                        }, rt::literal(b"mode\0")), rt::literal(b" = \0")), mode));
                                                    }
                                                    let _gtest_trace_3 = rt::guard(gtest_trace_3);
                                                    while !mode_done {
                                                        let value = GraphTest::parameter(this as *mut GraphTest, 0);
                                                        let mut effect =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        let control =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        effect = TFGraph::new_node_node_node_operator_3(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::checked_float64_to_int32(
                                                                RedundancyEliminationTest::simplified(
                                                                    this as *mut RedundancyEliminationTest,
                                                                ),
                                                                mode,
                                                                &raw const feedback1,
                                                            ),
                                                            value,
                                                            effect,
                                                            control,
                                                        );
                                                        let check1 = effect;
                                                        let r1 = RedundancyEliminationTest::reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check1,
                                                        );
                                                        {
                                                            rt::scoped!(
                                                                AssertionResultExpectation,
                                                                gtest_are_ = AssertionResultExpectation {
                                                                    assertion_result: AssertionResult::from_bool(
                                                                        r1.changed()
                                                                    ),
                                                                    expected_result: true
                                                                }
                                                            );
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, basic_string<i8>);
                                                                    rt::temp!(t_3, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 257, <basic_string<i8>>::to_string_view({
                                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                                c"r1.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r1.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 258, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::assign(t_2.live(), a);
                                                                }
                                                            }
                                                        }
                                                        effect = TFGraph::new_node_node_node_operator_3(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::checked_float64_to_int32(
                                                                RedundancyEliminationTest::simplified(
                                                                    this as *mut RedundancyEliminationTest,
                                                                ),
                                                                mode,
                                                                &raw const feedback2,
                                                            ),
                                                            value,
                                                            effect,
                                                            control,
                                                        );
                                                        let check2 = effect;
                                                        let r2 = RedundancyEliminationTest::reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check2,
                                                        );
                                                        {
                                                            rt::scoped!(
                                                                AssertionResultExpectation,
                                                                gtest_are_ = AssertionResultExpectation {
                                                                    assertion_result: AssertionResult::from_bool(
                                                                        r2.changed()
                                                                    ),
                                                                    expected_result: true
                                                                }
                                                            );
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, basic_string<i8>);
                                                                    rt::temp!(t_3, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 264, <basic_string<i8>>::to_string_view({
                                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                                c"r2.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r2.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 265, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::assign(t_2.live(), a);
                                                                }
                                                            }
                                                        }
                                                        mode_done = true;
                                                    }
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_FLOAT64_TO_INT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_float64_to_int32_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_FLOAT64_TO_INT32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckedFloat64ToInt32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckedFloat64ToInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    245,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                245,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                245,
            ),
            UniquePtrRedundancyEliminationTestCheckedFloat64ToInt32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestCheckedFloat64ToInt32Test>>(TestFactoryImplVtable::<RedundancyEliminationTestCheckedFloat64ToInt32Test>::new_redundancy_elimination_test_checked_float64_to_int32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckedFloat64ToInt32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_CHECKED_FLOAT64_TO_INT32_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckedFloat64ToInt32
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedFloat64ToInt32TestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedFloat64ToInt32Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedFloat64ToInt32Test),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedFloat64ToInt32Test),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedFloat64ToInt32Test),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedFloat64ToInt32Test),
    pub setup: unsafe fn(*mut RedundancyEliminationTestCheckedFloat64ToInt32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_FLOAT64_TO_INT32_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedFloat64ToInt32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestCheckedFloat64ToInt32TestVtable {
        destroy: RedundancyEliminationTestCheckedFloat64ToInt32Test::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestCheckedFloat64ToInt32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestCheckedFloat64ToInt32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// checked_float64_to_int64

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedFloat64ToInt64Test {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckedFloat64ToInt64Test {
    pub unsafe fn test_body(this: *mut Self) {
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            275,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            276,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        for mode in rt::values_in(CHECK_FOR_MINUS_ZERO_MODES.p()) {
                                            let mut mode_done = false;
                                            while !mode_done {
                                                {
                                                    rt::local!(gtest_trace_3, ScopedTrace);
                                                    {
                                                        rt::temp!(t, Message);
                                                        ScopedTrace::construct_message(gtest_trace_3, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 277, Message::shl_3::<CheckForMinusZeroMode>(Message::shl_i8_array::<4>(Message::shl_i8_array::<5>({
                                                            Message::construct(t.p());
                                                            t.live()
                                                        }, rt::literal(b"mode\0")), rt::literal(b" = \0")), mode));
                                                    }
                                                    let _gtest_trace_3 = rt::guard(gtest_trace_3);
                                                    while !mode_done {
                                                        let value = GraphTest::parameter(this as *mut GraphTest, 0);
                                                        let mut effect =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        let control =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        effect = TFGraph::new_node_node_node_operator_3(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::checked_float64_to_int64(
                                                                RedundancyEliminationTest::simplified(
                                                                    this as *mut RedundancyEliminationTest,
                                                                ),
                                                                mode,
                                                                &raw const feedback1,
                                                            ),
                                                            value,
                                                            effect,
                                                            control,
                                                        );
                                                        let check1 = effect;
                                                        let r1 = RedundancyEliminationTest::reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check1,
                                                        );
                                                        {
                                                            rt::scoped!(
                                                                AssertionResultExpectation,
                                                                gtest_are_ = AssertionResultExpectation {
                                                                    assertion_result: AssertionResult::from_bool(
                                                                        r1.changed()
                                                                    ),
                                                                    expected_result: true
                                                                }
                                                            );
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, basic_string<i8>);
                                                                    rt::temp!(t_3, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 286, <basic_string<i8>>::to_string_view({
                                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                                c"r1.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r1.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 287, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::assign(t_2.live(), a);
                                                                }
                                                            }
                                                        }
                                                        effect = TFGraph::new_node_node_node_operator_3(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::checked_float64_to_int64(
                                                                RedundancyEliminationTest::simplified(
                                                                    this as *mut RedundancyEliminationTest,
                                                                ),
                                                                mode,
                                                                &raw const feedback2,
                                                            ),
                                                            value,
                                                            effect,
                                                            control,
                                                        );
                                                        let check2 = effect;
                                                        let r2 = RedundancyEliminationTest::reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check2,
                                                        );
                                                        {
                                                            rt::scoped!(
                                                                AssertionResultExpectation,
                                                                gtest_are_ = AssertionResultExpectation {
                                                                    assertion_result: AssertionResult::from_bool(
                                                                        r2.changed()
                                                                    ),
                                                                    expected_result: true
                                                                }
                                                            );
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, basic_string<i8>);
                                                                    rt::temp!(t_3, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 293, <basic_string<i8>>::to_string_view({
                                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                                c"r2.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r2.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 294, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::assign(t_2.live(), a);
                                                                }
                                                            }
                                                        }
                                                        mode_done = true;
                                                    }
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_FLOAT64_TO_INT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_float64_to_int64_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_FLOAT64_TO_INT64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckedFloat64ToInt64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckedFloat64ToInt64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    274,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                274,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                274,
            ),
            UniquePtrRedundancyEliminationTestCheckedFloat64ToInt64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestCheckedFloat64ToInt64Test>>(TestFactoryImplVtable::<RedundancyEliminationTestCheckedFloat64ToInt64Test>::new_redundancy_elimination_test_checked_float64_to_int64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckedFloat64ToInt64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_CHECKED_FLOAT64_TO_INT64_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // checked_float64_to_int64
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedFloat64ToInt64TestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedFloat64ToInt64Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedFloat64ToInt64Test),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedFloat64ToInt64Test),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedFloat64ToInt64Test),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedFloat64ToInt64Test),
    pub setup: unsafe fn(*mut RedundancyEliminationTestCheckedFloat64ToInt64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_FLOAT64_TO_INT64_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedFloat64ToInt64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestCheckedFloat64ToInt64TestVtable {
        destroy: RedundancyEliminationTestCheckedFloat64ToInt64Test::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestCheckedFloat64ToInt64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestCheckedFloat64ToInt64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// checked_int32_to_tagged_signed

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedInt32ToTaggedSignedTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckedInt32ToTaggedSignedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            304,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            305,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        let value = GraphTest::parameter(this as *mut GraphTest, 0);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_operator_3(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_int32_to_tagged_signed(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 314, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 315, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_operator_3(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_int32_to_tagged_signed(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 321, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 322, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_INT32_TO_TAGGED_SIGNED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_int32_to_tagged_signed_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_INT32_TO_TAGGED_SIGNED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckedInt32ToTaggedSignedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckedInt32ToTaggedSigned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    303,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                303,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                303,
            ),
            UniquePtrRedundancyEliminationTestCheckedInt32ToTaggedSignedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestCheckedInt32ToTaggedSignedTest>>(TestFactoryImplVtable::<RedundancyEliminationTestCheckedInt32ToTaggedSignedTest>::new_redundancy_elimination_test_checked_int32_to_tagged_signed_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckedInt32ToTaggedSignedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_CHECKED_INT32_TO_TAGGED_SIGNED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // checked_int32_to_tagged_signed
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedInt32ToTaggedSignedTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedInt32ToTaggedSignedTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedInt32ToTaggedSignedTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedInt32ToTaggedSignedTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedInt32ToTaggedSignedTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedInt32ToTaggedSignedTest),
    pub setup:
        unsafe fn(*mut RedundancyEliminationTestCheckedInt32ToTaggedSignedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_INT32_TO_TAGGED_SIGNED_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedInt32ToTaggedSignedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestCheckedInt32ToTaggedSignedTestVtable {
        destroy: RedundancyEliminationTestCheckedInt32ToTaggedSignedTest::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestCheckedInt32ToTaggedSignedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestCheckedInt32ToTaggedSignedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// checked_int64_to_int32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedInt64ToInt32Test {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckedInt64ToInt32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            331,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            332,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        let value = GraphTest::parameter(this as *mut GraphTest, 0);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_operator_3(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_int64_to_int32(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 340, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 341, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_operator_3(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_int64_to_int32(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 346, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 347, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_INT64_TO_INT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_int64_to_int32_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_INT64_TO_INT32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckedInt64ToInt32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckedInt64ToInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    330,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                330,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                330,
            ),
            UniquePtrRedundancyEliminationTestCheckedInt64ToInt32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestCheckedInt64ToInt32Test>>(TestFactoryImplVtable::<RedundancyEliminationTestCheckedInt64ToInt32Test>::new_redundancy_elimination_test_checked_int64_to_int32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckedInt64ToInt32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_CHECKED_INT64_TO_INT32_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // checked_int64_to_int32
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedInt64ToInt32TestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedInt64ToInt32Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedInt64ToInt32Test),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedInt64ToInt32Test),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedInt64ToInt32Test),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedInt64ToInt32Test),
    pub setup: unsafe fn(*mut RedundancyEliminationTestCheckedInt64ToInt32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_INT64_TO_INT32_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedInt64ToInt32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestCheckedInt64ToInt32TestVtable {
        destroy: RedundancyEliminationTestCheckedInt64ToInt32Test::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestCheckedInt64ToInt32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestCheckedInt64ToInt32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// checked_int64_to_tagged_signed

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedInt64ToTaggedSignedTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckedInt64ToTaggedSignedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            356,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            357,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        let value = GraphTest::parameter(this as *mut GraphTest, 0);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_operator_3(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_int64_to_tagged_signed(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 366, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 367, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_operator_3(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_int64_to_tagged_signed(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 373, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 374, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_INT64_TO_TAGGED_SIGNED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_int64_to_tagged_signed_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_INT64_TO_TAGGED_SIGNED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckedInt64ToTaggedSignedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckedInt64ToTaggedSigned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    355,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                355,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                355,
            ),
            UniquePtrRedundancyEliminationTestCheckedInt64ToTaggedSignedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestCheckedInt64ToTaggedSignedTest>>(TestFactoryImplVtable::<RedundancyEliminationTestCheckedInt64ToTaggedSignedTest>::new_redundancy_elimination_test_checked_int64_to_tagged_signed_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckedInt64ToTaggedSignedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_CHECKED_INT64_TO_TAGGED_SIGNED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // checked_int64_to_tagged_signed
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedInt64ToTaggedSignedTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedInt64ToTaggedSignedTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedInt64ToTaggedSignedTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedInt64ToTaggedSignedTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedInt64ToTaggedSignedTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedInt64ToTaggedSignedTest),
    pub setup:
        unsafe fn(*mut RedundancyEliminationTestCheckedInt64ToTaggedSignedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_INT64_TO_TAGGED_SIGNED_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedInt64ToTaggedSignedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestCheckedInt64ToTaggedSignedTestVtable {
        destroy: RedundancyEliminationTestCheckedInt64ToTaggedSignedTest::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestCheckedInt64ToTaggedSignedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestCheckedInt64ToTaggedSignedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// checked_tagged_signed_to_int32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedSignedToInt32Test {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckedTaggedSignedToInt32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            383,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            384,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        let value = GraphTest::parameter(this as *mut GraphTest, 0);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_operator_3(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_tagged_signed_to_int32(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 393, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 394, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_operator_3(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_tagged_signed_to_int32(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 400, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 401, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_SIGNED_TO_INT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_tagged_signed_to_int32_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_SIGNED_TO_INT32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckedTaggedSignedToInt32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckedTaggedSignedToInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    382,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                382,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                382,
            ),
            UniquePtrRedundancyEliminationTestCheckedTaggedSignedToInt32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestCheckedTaggedSignedToInt32Test>>(TestFactoryImplVtable::<RedundancyEliminationTestCheckedTaggedSignedToInt32Test>::new_redundancy_elimination_test_checked_tagged_signed_to_int32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckedTaggedSignedToInt32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_SIGNED_TO_INT32_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // checked_tagged_signed_to_int32
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedSignedToInt32TestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedSignedToInt32Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedSignedToInt32Test),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedSignedToInt32Test),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedSignedToInt32Test),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedSignedToInt32Test),
    pub setup:
        unsafe fn(*mut RedundancyEliminationTestCheckedTaggedSignedToInt32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_SIGNED_TO_INT32_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedTaggedSignedToInt32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestCheckedTaggedSignedToInt32TestVtable {
        destroy: RedundancyEliminationTestCheckedTaggedSignedToInt32Test::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestCheckedTaggedSignedToInt32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestCheckedTaggedSignedToInt32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// checked_tagged_to_float64

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedToFloat64Test {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckedTaggedToFloat64Test {
    pub unsafe fn test_body(this: *mut Self) {
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            410,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            411,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        for mode in rt::values_in(CHECK_TAGGED_INPUT_MODES.p()) {
                                            let mut mode_done = false;
                                            while !mode_done {
                                                {
                                                    rt::local!(gtest_trace_3, ScopedTrace);
                                                    {
                                                        rt::temp!(t, Message);
                                                        ScopedTrace::construct_message(gtest_trace_3, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 412, Message::shl_3::<CheckTaggedInputMode>(Message::shl_i8_array::<4>(Message::shl_i8_array::<5>({
                                                            Message::construct(t.p());
                                                            t.live()
                                                        }, rt::literal(b"mode\0")), rt::literal(b" = \0")), mode));
                                                    }
                                                    let _gtest_trace_3 = rt::guard(gtest_trace_3);
                                                    while !mode_done {
                                                        let value = GraphTest::parameter(this as *mut GraphTest, 0);
                                                        let mut effect =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        let control =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        effect = TFGraph::new_node_node_node_operator_3(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::checked_tagged_to_float64(
                                                                RedundancyEliminationTest::simplified(
                                                                    this as *mut RedundancyEliminationTest,
                                                                ),
                                                                mode,
                                                                &raw const feedback1,
                                                            ),
                                                            value,
                                                            effect,
                                                            control,
                                                        );
                                                        let check1 = effect;
                                                        let r1 = RedundancyEliminationTest::reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check1,
                                                        );
                                                        {
                                                            rt::scoped!(
                                                                AssertionResultExpectation,
                                                                gtest_are_ = AssertionResultExpectation {
                                                                    assertion_result: AssertionResult::from_bool(
                                                                        r1.changed()
                                                                    ),
                                                                    expected_result: true
                                                                }
                                                            );
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, basic_string<i8>);
                                                                    rt::temp!(t_3, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 421, <basic_string<i8>>::to_string_view({
                                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                                c"r1.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r1.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 422, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::assign(t_2.live(), a);
                                                                }
                                                            }
                                                        }
                                                        effect = TFGraph::new_node_node_node_operator_3(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::checked_tagged_to_float64(
                                                                RedundancyEliminationTest::simplified(
                                                                    this as *mut RedundancyEliminationTest,
                                                                ),
                                                                mode,
                                                                &raw const feedback2,
                                                            ),
                                                            value,
                                                            effect,
                                                            control,
                                                        );
                                                        let check2 = effect;
                                                        let r2 = RedundancyEliminationTest::reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check2,
                                                        );
                                                        {
                                                            rt::scoped!(
                                                                AssertionResultExpectation,
                                                                gtest_are_ = AssertionResultExpectation {
                                                                    assertion_result: AssertionResult::from_bool(
                                                                        r2.changed()
                                                                    ),
                                                                    expected_result: true
                                                                }
                                                            );
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, basic_string<i8>);
                                                                    rt::temp!(t_3, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 428, <basic_string<i8>>::to_string_view({
                                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                                c"r2.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r2.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 429, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::assign(t_2.live(), a);
                                                                }
                                                            }
                                                        }
                                                        mode_done = true;
                                                    }
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_FLOAT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_tagged_to_float64_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_FLOAT64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckedTaggedToFloat64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckedTaggedToFloat64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    409,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                409,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                409,
            ),
            UniquePtrRedundancyEliminationTestCheckedTaggedToFloat64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestCheckedTaggedToFloat64Test>>(TestFactoryImplVtable::<RedundancyEliminationTestCheckedTaggedToFloat64Test>::new_redundancy_elimination_test_checked_tagged_to_float64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckedTaggedToFloat64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_FLOAT64_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // checked_tagged_to_float64
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedToFloat64TestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToFloat64Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToFloat64Test),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToFloat64Test),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToFloat64Test),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToFloat64Test),
    pub setup:
        unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToFloat64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_FLOAT64_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedTaggedToFloat64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestCheckedTaggedToFloat64TestVtable {
        destroy: RedundancyEliminationTestCheckedTaggedToFloat64Test::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestCheckedTaggedToFloat64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestCheckedTaggedToFloat64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test {
    pub unsafe fn test_body(this: *mut Self) {
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            437,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            438,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        let value = GraphTest::parameter(this as *mut GraphTest, 0);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        // If the check passed for CheckTaggedInputMode::kNumber, it'll
                                        // also pass later for CheckTaggedInputMode::kNumberOrOddball.
                                        effect = TFGraph::new_node_node_node_operator_3(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_tagged_to_float64(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                CheckTaggedInputMode::Number,
                                                &raw const feedback1,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 450, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 451, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_operator_3(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_tagged_to_float64(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                CheckTaggedInputMode::NumberOrOddball,
                                                &raw const feedback2,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 458, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 459, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_FLOAT64_SUBSUBMED_BY_CHECKED_TAGGED_TO_FLOAT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_tagged_to_float64_subsubmed_by_checked_tagged_to_float64_test_test_info()
 {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_FLOAT64_SUBSUBMED_BY_CHECKED_TAGGED_TO_FLOAT64_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    436,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                436,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                436,
            ),
            UniquePtrRedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test>>(TestFactoryImplVtable::<RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test>::new_redundancy_elimination_test_checked_tagged_to_float64_subsubmed_by_checked_tagged_to_float64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) = &raw const REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_FLOAT64_SUBSUBMED_BY_CHECKED_TAGGED_TO_FLOAT64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64TestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_FLOAT64_SUBSUBMED_BY_CHECKED_TAGGED_TO_FLOAT64_TEST_VTABLE:
    rt::Const<(rt::VTable<RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64TestVtable {
            destroy: RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test::destroy,
            delete: |p0| unsafe {
                RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RedundancyEliminationTestCheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

// -----------------------------------------------------------------------------
// checked_tagged_to_int32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedToInt32Test {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckedTaggedToInt32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            468,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            469,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        for mode in rt::values_in(CHECK_FOR_MINUS_ZERO_MODES.p()) {
                                            let mut mode_done = false;
                                            while !mode_done {
                                                {
                                                    rt::local!(gtest_trace_3, ScopedTrace);
                                                    {
                                                        rt::temp!(t, Message);
                                                        ScopedTrace::construct_message(gtest_trace_3, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 470, Message::shl_3::<CheckForMinusZeroMode>(Message::shl_i8_array::<4>(Message::shl_i8_array::<5>({
                                                            Message::construct(t.p());
                                                            t.live()
                                                        }, rt::literal(b"mode\0")), rt::literal(b" = \0")), mode));
                                                    }
                                                    let _gtest_trace_3 = rt::guard(gtest_trace_3);
                                                    while !mode_done {
                                                        let value = GraphTest::parameter(this as *mut GraphTest, 0);
                                                        let mut effect =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        let control =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        effect = TFGraph::new_node_node_node_operator_3(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::checked_tagged_to_int32(
                                                                RedundancyEliminationTest::simplified(
                                                                    this as *mut RedundancyEliminationTest,
                                                                ),
                                                                mode,
                                                                &raw const feedback1,
                                                            ),
                                                            value,
                                                            effect,
                                                            control,
                                                        );
                                                        let check1 = effect;
                                                        let r1 = RedundancyEliminationTest::reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check1,
                                                        );
                                                        {
                                                            rt::scoped!(
                                                                AssertionResultExpectation,
                                                                gtest_are_ = AssertionResultExpectation {
                                                                    assertion_result: AssertionResult::from_bool(
                                                                        r1.changed()
                                                                    ),
                                                                    expected_result: true
                                                                }
                                                            );
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, basic_string<i8>);
                                                                    rt::temp!(t_3, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 479, <basic_string<i8>>::to_string_view({
                                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                                c"r1.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r1.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 480, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::assign(t_2.live(), a);
                                                                }
                                                            }
                                                        }
                                                        effect = TFGraph::new_node_node_node_operator_3(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::checked_tagged_to_int32(
                                                                RedundancyEliminationTest::simplified(
                                                                    this as *mut RedundancyEliminationTest,
                                                                ),
                                                                mode,
                                                                &raw const feedback2,
                                                            ),
                                                            value,
                                                            effect,
                                                            control,
                                                        );
                                                        let check2 = effect;
                                                        let r2 = RedundancyEliminationTest::reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check2,
                                                        );
                                                        {
                                                            rt::scoped!(
                                                                AssertionResultExpectation,
                                                                gtest_are_ = AssertionResultExpectation {
                                                                    assertion_result: AssertionResult::from_bool(
                                                                        r2.changed()
                                                                    ),
                                                                    expected_result: true
                                                                }
                                                            );
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, basic_string<i8>);
                                                                    rt::temp!(t_3, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 486, <basic_string<i8>>::to_string_view({
                                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                                c"r2.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r2.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 487, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::assign(t_2.live(), a);
                                                                }
                                                            }
                                                        }
                                                        mode_done = true;
                                                    }
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_INT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_tagged_to_int32_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_INT32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckedTaggedToInt32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckedTaggedToInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    467,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                467,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                467,
            ),
            UniquePtrRedundancyEliminationTestCheckedTaggedToInt32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestCheckedTaggedToInt32Test>>(TestFactoryImplVtable::<RedundancyEliminationTestCheckedTaggedToInt32Test>::new_redundancy_elimination_test_checked_tagged_to_int32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckedTaggedToInt32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_INT32_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // checked_tagged_to_int32
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedToInt32TestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt32Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt32Test),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt32Test),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt32Test),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt32Test),
    pub setup: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_INT32_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedTaggedToInt32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestCheckedTaggedToInt32TestVtable {
        destroy: RedundancyEliminationTestCheckedTaggedToInt32Test::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestCheckedTaggedToInt32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestCheckedTaggedToInt32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            495,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            496,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        for mode in rt::values_in(CHECK_FOR_MINUS_ZERO_MODES.p()) {
                                            let mut mode_done = false;
                                            while !mode_done {
                                                {
                                                    rt::local!(gtest_trace_3, ScopedTrace);
                                                    {
                                                        rt::temp!(t, Message);
                                                        ScopedTrace::construct_message(gtest_trace_3, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 497, Message::shl_3::<CheckForMinusZeroMode>(Message::shl_i8_array::<4>(Message::shl_i8_array::<5>({
                                                            Message::construct(t.p());
                                                            t.live()
                                                        }, rt::literal(b"mode\0")), rt::literal(b" = \0")), mode));
                                                    }
                                                    let _gtest_trace_3 = rt::guard(gtest_trace_3);
                                                    while !mode_done {
                                                        let value = GraphTest::parameter(this as *mut GraphTest, 0);
                                                        let mut effect =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        let control =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        effect = TFGraph::new_node_node_node_operator_3(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::checked_tagged_signed_to_int32(
                                                                RedundancyEliminationTest::simplified(
                                                                    this as *mut RedundancyEliminationTest,
                                                                ),
                                                                &raw const feedback1,
                                                            ),
                                                            value,
                                                            effect,
                                                            control,
                                                        );
                                                        let check1 = effect;
                                                        let r1 = RedundancyEliminationTest::reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check1,
                                                        );
                                                        {
                                                            rt::scoped!(
                                                                AssertionResultExpectation,
                                                                gtest_are_ = AssertionResultExpectation {
                                                                    assertion_result: AssertionResult::from_bool(
                                                                        r1.changed()
                                                                    ),
                                                                    expected_result: true
                                                                }
                                                            );
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, basic_string<i8>);
                                                                    rt::temp!(t_3, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 506, <basic_string<i8>>::to_string_view({
                                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                                c"r1.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r1.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 507, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::assign(t_2.live(), a);
                                                                }
                                                            }
                                                        }
                                                        effect = TFGraph::new_node_node_node_operator_3(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::checked_tagged_to_int32(
                                                                RedundancyEliminationTest::simplified(
                                                                    this as *mut RedundancyEliminationTest,
                                                                ),
                                                                mode,
                                                                &raw const feedback2,
                                                            ),
                                                            value,
                                                            effect,
                                                            control,
                                                        );
                                                        let check2 = effect;
                                                        let r2 = RedundancyEliminationTest::reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check2,
                                                        );
                                                        {
                                                            rt::scoped!(
                                                                AssertionResultExpectation,
                                                                gtest_are_ = AssertionResultExpectation {
                                                                    assertion_result: AssertionResult::from_bool(
                                                                        r2.changed()
                                                                    ),
                                                                    expected_result: true
                                                                }
                                                            );
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, basic_string<i8>);
                                                                    rt::temp!(t_3, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 513, <basic_string<i8>>::to_string_view({
                                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                                c"r2.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r2.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 514, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::assign(t_2.live(), a);
                                                                }
                                                            }
                                                        }
                                                        mode_done = true;
                                                    }
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_INT32_SUBSUMED_BY_CHECKED_TAGGED_SIGNED_TO_INT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_tagged_to_int32_subsumed_by_checked_tagged_signed_to_int32_test_test_info()
 {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_INT32_SUBSUMED_BY_CHECKED_TAGGED_SIGNED_TO_INT32_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    494,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                494,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                494,
            ),
            UniquePtrRedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test>>(TestFactoryImplVtable::<RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test>::new_redundancy_elimination_test_checked_tagged_to_int32_subsumed_by_checked_tagged_signed_to_int32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) = &raw const REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_INT32_SUBSUMED_BY_CHECKED_TAGGED_SIGNED_TO_INT32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32TestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test),
    pub tear_down:
        unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test),
    pub test_body:
        unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_INT32_SUBSUMED_BY_CHECKED_TAGGED_SIGNED_TO_INT32_TEST_VTABLE: rt::Const<(rt::VTable<RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32TestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32TestVtable { destroy: RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test::destroy, delete: |p0| unsafe {
        RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: RedundancyEliminationTestCheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32Test::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

// -----------------------------------------------------------------------------
// checked_tagged_to_int64

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedToInt64Test {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckedTaggedToInt64Test {
    pub unsafe fn test_body(this: *mut Self) {
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            524,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            525,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        for mode in rt::values_in(CHECK_FOR_MINUS_ZERO_MODES.p()) {
                                            let mut mode_done = false;
                                            while !mode_done {
                                                {
                                                    rt::local!(gtest_trace_3, ScopedTrace);
                                                    {
                                                        rt::temp!(t, Message);
                                                        ScopedTrace::construct_message(gtest_trace_3, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 526, Message::shl_3::<CheckForMinusZeroMode>(Message::shl_i8_array::<4>(Message::shl_i8_array::<5>({
                                                            Message::construct(t.p());
                                                            t.live()
                                                        }, rt::literal(b"mode\0")), rt::literal(b" = \0")), mode));
                                                    }
                                                    let _gtest_trace_3 = rt::guard(gtest_trace_3);
                                                    while !mode_done {
                                                        let value = GraphTest::parameter(this as *mut GraphTest, 0);
                                                        let mut effect =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        let control =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        effect = TFGraph::new_node_node_node_operator_3(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::checked_tagged_to_int64(
                                                                RedundancyEliminationTest::simplified(
                                                                    this as *mut RedundancyEliminationTest,
                                                                ),
                                                                mode,
                                                                &raw const feedback1,
                                                            ),
                                                            value,
                                                            effect,
                                                            control,
                                                        );
                                                        let check1 = effect;
                                                        let r1 = RedundancyEliminationTest::reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check1,
                                                        );
                                                        {
                                                            rt::scoped!(
                                                                AssertionResultExpectation,
                                                                gtest_are_ = AssertionResultExpectation {
                                                                    assertion_result: AssertionResult::from_bool(
                                                                        r1.changed()
                                                                    ),
                                                                    expected_result: true
                                                                }
                                                            );
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, basic_string<i8>);
                                                                    rt::temp!(t_3, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 535, <basic_string<i8>>::to_string_view({
                                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                                c"r1.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r1.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 536, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::assign(t_2.live(), a);
                                                                }
                                                            }
                                                        }
                                                        effect = TFGraph::new_node_node_node_operator_3(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::checked_tagged_to_int64(
                                                                RedundancyEliminationTest::simplified(
                                                                    this as *mut RedundancyEliminationTest,
                                                                ),
                                                                mode,
                                                                &raw const feedback2,
                                                            ),
                                                            value,
                                                            effect,
                                                            control,
                                                        );
                                                        let check2 = effect;
                                                        let r2 = RedundancyEliminationTest::reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check2,
                                                        );
                                                        {
                                                            rt::scoped!(
                                                                AssertionResultExpectation,
                                                                gtest_are_ = AssertionResultExpectation {
                                                                    assertion_result: AssertionResult::from_bool(
                                                                        r2.changed()
                                                                    ),
                                                                    expected_result: true
                                                                }
                                                            );
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, basic_string<i8>);
                                                                    rt::temp!(t_3, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 542, <basic_string<i8>>::to_string_view({
                                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                                c"r2.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r2.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 543, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::assign(t_2.live(), a);
                                                                }
                                                            }
                                                        }
                                                        mode_done = true;
                                                    }
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_INT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_tagged_to_int64_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_INT64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckedTaggedToInt64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckedTaggedToInt64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    523,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                523,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                523,
            ),
            UniquePtrRedundancyEliminationTestCheckedTaggedToInt64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestCheckedTaggedToInt64Test>>(TestFactoryImplVtable::<RedundancyEliminationTestCheckedTaggedToInt64Test>::new_redundancy_elimination_test_checked_tagged_to_int64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckedTaggedToInt64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_INT64_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // checked_tagged_to_int64
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedToInt64TestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt64Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt64Test),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt64Test),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt64Test),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt64Test),
    pub setup: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToInt64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_INT64_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedTaggedToInt64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestCheckedTaggedToInt64TestVtable {
        destroy: RedundancyEliminationTestCheckedTaggedToInt64Test::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestCheckedTaggedToInt64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestCheckedTaggedToInt64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// checked_tagged_to_tagged_pointer

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedToTaggedPointerTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckedTaggedToTaggedPointerTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            553,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            554,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        let value = GraphTest::parameter(this as *mut GraphTest, 0);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_operator_3(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_tagged_to_tagged_pointer(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 563, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 564, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_operator_3(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_tagged_to_tagged_pointer(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 570, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 571, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_TAGGED_POINTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_tagged_to_tagged_pointer_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_TAGGED_POINTER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckedTaggedToTaggedPointerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckedTaggedToTaggedPointer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    552,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                552,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                552,
            ),
            UniquePtrRedundancyEliminationTestCheckedTaggedToTaggedPointerTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RedundancyEliminationTestCheckedTaggedToTaggedPointerTest>,
                >(TestFactoryImplVtable::<
                    RedundancyEliminationTestCheckedTaggedToTaggedPointerTest,
                >::new_redundancy_elimination_test_checked_tagged_to_tagged_pointer_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckedTaggedToTaggedPointerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_TAGGED_POINTER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // checked_tagged_to_tagged_pointer
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedToTaggedPointerTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToTaggedPointerTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToTaggedPointerTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToTaggedPointerTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToTaggedPointerTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToTaggedPointerTest),
    pub setup:
        unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToTaggedPointerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_TAGGED_POINTER_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedTaggedToTaggedPointerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestCheckedTaggedToTaggedPointerTestVtable {
        destroy: RedundancyEliminationTestCheckedTaggedToTaggedPointerTest::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestCheckedTaggedToTaggedPointerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestCheckedTaggedToTaggedPointerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// checked_tagged_to_tagged_signed

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedToTaggedSignedTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckedTaggedToTaggedSignedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            580,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            581,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        let value = GraphTest::parameter(this as *mut GraphTest, 0);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_operator_3(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_tagged_to_tagged_signed(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 590, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 591, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_operator_3(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_tagged_to_tagged_signed(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 597, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 598, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_TAGGED_SIGNED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_tagged_to_tagged_signed_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_TAGGED_SIGNED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckedTaggedToTaggedSignedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckedTaggedToTaggedSigned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    579,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                579,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                579,
            ),
            UniquePtrRedundancyEliminationTestCheckedTaggedToTaggedSignedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestCheckedTaggedToTaggedSignedTest>>(TestFactoryImplVtable::<RedundancyEliminationTestCheckedTaggedToTaggedSignedTest>::new_redundancy_elimination_test_checked_tagged_to_tagged_signed_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckedTaggedToTaggedSignedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_TAGGED_SIGNED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // checked_tagged_to_tagged_signed
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTaggedToTaggedSignedTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToTaggedSignedTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToTaggedSignedTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToTaggedSignedTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToTaggedSignedTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToTaggedSignedTest),
    pub setup:
        unsafe fn(*mut RedundancyEliminationTestCheckedTaggedToTaggedSignedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TAGGED_TO_TAGGED_SIGNED_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedTaggedToTaggedSignedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestCheckedTaggedToTaggedSignedTestVtable {
        destroy: RedundancyEliminationTestCheckedTaggedToTaggedSignedTest::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestCheckedTaggedToTaggedSignedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestCheckedTaggedToTaggedSignedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// checked_truncate_tagged_to_word32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTruncateTaggedToWord32Test {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckedTruncateTaggedToWord32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            607,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            608,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        for mode in rt::values_in(CHECK_TAGGED_INPUT_MODES.p()) {
                                            let mut mode_done = false;
                                            while !mode_done {
                                                {
                                                    rt::local!(gtest_trace_3, ScopedTrace);
                                                    {
                                                        rt::temp!(t, Message);
                                                        ScopedTrace::construct_message(gtest_trace_3, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 609, Message::shl_3::<CheckTaggedInputMode>(Message::shl_i8_array::<4>(Message::shl_i8_array::<5>({
                                                            Message::construct(t.p());
                                                            t.live()
                                                        }, rt::literal(b"mode\0")), rt::literal(b" = \0")), mode));
                                                    }
                                                    let _gtest_trace_3 = rt::guard(gtest_trace_3);
                                                    while !mode_done {
                                                        let value = GraphTest::parameter(this as *mut GraphTest, 0);
                                                        let mut effect =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        let control =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        effect = TFGraph::new_node_node_node_operator_3(GraphTest::graph(this as *mut GraphTest), SimplifiedOperatorBuilder::checked_truncate_tagged_to_word32(RedundancyEliminationTest::simplified(this as *mut RedundancyEliminationTest), mode, &raw const feedback1), value, effect, control);
                                                        let check1 = effect;
                                                        let r1 = RedundancyEliminationTest::reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check1,
                                                        );
                                                        {
                                                            rt::scoped!(
                                                                AssertionResultExpectation,
                                                                gtest_are_ = AssertionResultExpectation {
                                                                    assertion_result: AssertionResult::from_bool(
                                                                        r1.changed()
                                                                    ),
                                                                    expected_result: true
                                                                }
                                                            );
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, basic_string<i8>);
                                                                    rt::temp!(t_3, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 618, <basic_string<i8>>::to_string_view({
                                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                                c"r1.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r1.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 619, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::assign(t_2.live(), a);
                                                                }
                                                            }
                                                        }
                                                        effect = TFGraph::new_node_node_node_operator_3(GraphTest::graph(this as *mut GraphTest), SimplifiedOperatorBuilder::checked_truncate_tagged_to_word32(RedundancyEliminationTest::simplified(this as *mut RedundancyEliminationTest), mode, &raw const feedback2), value, effect, control);
                                                        let check2 = effect;
                                                        let r2 = RedundancyEliminationTest::reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check2,
                                                        );
                                                        {
                                                            rt::scoped!(
                                                                AssertionResultExpectation,
                                                                gtest_are_ = AssertionResultExpectation {
                                                                    assertion_result: AssertionResult::from_bool(
                                                                        r2.changed()
                                                                    ),
                                                                    expected_result: true
                                                                }
                                                            );
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, basic_string<i8>);
                                                                    rt::temp!(t_3, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 625, <basic_string<i8>>::to_string_view({
                                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                                c"r2.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r2.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 626, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::assign(t_2.live(), a);
                                                                }
                                                            }
                                                        }
                                                        mode_done = true;
                                                    }
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TRUNCATE_TAGGED_TO_WORD32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_truncate_tagged_to_word32_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_TRUNCATE_TAGGED_TO_WORD32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckedTruncateTaggedToWord32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckedTruncateTaggedToWord32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    606,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                606,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                606,
            ),
            UniquePtrRedundancyEliminationTestCheckedTruncateTaggedToWord32Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RedundancyEliminationTestCheckedTruncateTaggedToWord32Test>,
                >(TestFactoryImplVtable::<
                    RedundancyEliminationTestCheckedTruncateTaggedToWord32Test,
                >::new_redundancy_elimination_test_checked_truncate_tagged_to_word32_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckedTruncateTaggedToWord32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_CHECKED_TRUNCATE_TAGGED_TO_WORD32_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // checked_truncate_tagged_to_word32
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTruncateTaggedToWord32TestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedTruncateTaggedToWord32Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedTruncateTaggedToWord32Test),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedTruncateTaggedToWord32Test),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedTruncateTaggedToWord32Test),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedTruncateTaggedToWord32Test),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestCheckedTruncateTaggedToWord32Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TRUNCATE_TAGGED_TO_WORD32_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedTruncateTaggedToWord32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestCheckedTruncateTaggedToWord32TestVtable {
        destroy: RedundancyEliminationTestCheckedTruncateTaggedToWord32Test::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestCheckedTruncateTaggedToWord32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestCheckedTruncateTaggedToWord32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            634,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            635,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        let value = GraphTest::parameter(this as *mut GraphTest, 0);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        // If the check passed for CheckTaggedInputMode::kNumber, it'll
                                        // also pass later for CheckTaggedInputMode::kNumberOrOddball.
                                        effect = TFGraph::new_node_node_node_operator_3(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_truncate_tagged_to_word32(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                CheckTaggedInputMode::Number,
                                                &raw const feedback1,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 647, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 648, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_operator_3(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_truncate_tagged_to_word32(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                CheckTaggedInputMode::NumberOrOddball,
                                                &raw const feedback2,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 655, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 656, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TRUNCATE_TAGGED_TO_WORD32_SUBSUMED_BY_CHECKED_TRUNCATE_TAGGED_TO_WORD32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_truncate_tagged_to_word32_subsumed_by_checked_truncate_tagged_to_word32_test_test_info()
 {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_TRUNCATE_TAGGED_TO_WORD32_SUBSUMED_BY_CHECKED_TRUNCATE_TAGGED_TO_WORD32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"CheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 633);
            t_2.live()
        }, get_type_id_redundancy_elimination_test(), SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 633), SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 633), UniquePtrRedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test>>(TestFactoryImplVtable::<RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test>::new_redundancy_elimination_test_checked_truncate_tagged_to_word32_subsumed_by_checked_truncate_tagged_to_word32_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) = &raw const REDUNDANCY_ELIMINATION_TEST_CHECKED_TRUNCATE_TAGGED_TO_WORD32_SUBSUMED_BY_CHECKED_TRUNCATE_TAGGED_TO_WORD32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32TestVtable {
    pub destroy: unsafe fn(
        *mut RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test,
    ),
    pub delete: unsafe fn(
        *mut RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test,
    ),
    pub set_up: unsafe fn(
        *mut RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test,
    ),
    pub tear_down: unsafe fn(
        *mut RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test,
    ),
    pub test_body: unsafe fn(
        *mut RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test,
    ),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_TRUNCATE_TAGGED_TO_WORD32_SUBSUMED_BY_CHECKED_TRUNCATE_TAGGED_TO_WORD32_TEST_VTABLE: rt::Const<(rt::VTable<RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32TestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32TestVtable { destroy: RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test::destroy, delete: |p0| unsafe {
        RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: RedundancyEliminationTestCheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32Test::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

// -----------------------------------------------------------------------------
// checked_uint32_bounds

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedUint32BoundsTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckedUint32BoundsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            665,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            666,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        let index = GraphTest::parameter(this as *mut GraphTest, 0);
                                        let length = GraphTest::parameter(this as *mut GraphTest, 1);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_uint32_bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                            ),
                                            index,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 676, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 677, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_uint32_bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                            ),
                                            index,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 683, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 684, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT32_BOUNDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_uint32_bounds_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT32_BOUNDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckedUint32BoundsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckedUint32Bounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    664,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                664,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                664,
            ),
            UniquePtrRedundancyEliminationTestCheckedUint32BoundsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestCheckedUint32BoundsTest>>(TestFactoryImplVtable::<RedundancyEliminationTestCheckedUint32BoundsTest>::new_redundancy_elimination_test_checked_uint32_bounds_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckedUint32BoundsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT32_BOUNDS_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // checked_uint32_bounds
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedUint32BoundsTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedUint32BoundsTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedUint32BoundsTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedUint32BoundsTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedUint32BoundsTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedUint32BoundsTest),
    pub setup: unsafe fn(*mut RedundancyEliminationTestCheckedUint32BoundsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT32_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedUint32BoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestCheckedUint32BoundsTestVtable {
        destroy: RedundancyEliminationTestCheckedUint32BoundsTest::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestCheckedUint32BoundsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestCheckedUint32BoundsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// CheckedUint32ToInt32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedUint32ToInt32Test {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckedUint32ToInt32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            693,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            694,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        let value = GraphTest::parameter(this as *mut GraphTest, 0);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_operator_3(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_uint32_to_int32(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 703, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 704, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_operator_3(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_uint32_to_int32(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 710, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 711, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT32_TO_INT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_uint32_to_int32_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT32_TO_INT32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckedUint32ToInt32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckedUint32ToInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    692,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                692,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                692,
            ),
            UniquePtrRedundancyEliminationTestCheckedUint32ToInt32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestCheckedUint32ToInt32Test>>(TestFactoryImplVtable::<RedundancyEliminationTestCheckedUint32ToInt32Test>::new_redundancy_elimination_test_checked_uint32_to_int32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckedUint32ToInt32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT32_TO_INT32_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckedUint32ToInt32
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedUint32ToInt32TestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedUint32ToInt32Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedUint32ToInt32Test),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedUint32ToInt32Test),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedUint32ToInt32Test),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedUint32ToInt32Test),
    pub setup: unsafe fn(*mut RedundancyEliminationTestCheckedUint32ToInt32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT32_TO_INT32_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedUint32ToInt32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestCheckedUint32ToInt32TestVtable {
        destroy: RedundancyEliminationTestCheckedUint32ToInt32Test::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestCheckedUint32ToInt32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestCheckedUint32ToInt32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// checked_uint32_to_tagged_signed

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedUint32ToTaggedSignedTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckedUint32ToTaggedSignedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            720,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            721,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        let value = GraphTest::parameter(this as *mut GraphTest, 0);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_operator_3(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_uint32_to_tagged_signed(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 730, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 731, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_operator_3(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_uint32_to_tagged_signed(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 737, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 738, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT32_TO_TAGGED_SIGNED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_uint32_to_tagged_signed_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT32_TO_TAGGED_SIGNED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckedUint32ToTaggedSignedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckedUint32ToTaggedSigned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    719,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                719,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                719,
            ),
            UniquePtrRedundancyEliminationTestCheckedUint32ToTaggedSignedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestCheckedUint32ToTaggedSignedTest>>(TestFactoryImplVtable::<RedundancyEliminationTestCheckedUint32ToTaggedSignedTest>::new_redundancy_elimination_test_checked_uint32_to_tagged_signed_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckedUint32ToTaggedSignedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT32_TO_TAGGED_SIGNED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // checked_uint32_to_tagged_signed
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedUint32ToTaggedSignedTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedUint32ToTaggedSignedTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedUint32ToTaggedSignedTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedUint32ToTaggedSignedTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedUint32ToTaggedSignedTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedUint32ToTaggedSignedTest),
    pub setup:
        unsafe fn(*mut RedundancyEliminationTestCheckedUint32ToTaggedSignedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT32_TO_TAGGED_SIGNED_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedUint32ToTaggedSignedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestCheckedUint32ToTaggedSignedTestVtable {
        destroy: RedundancyEliminationTestCheckedUint32ToTaggedSignedTest::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestCheckedUint32ToTaggedSignedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestCheckedUint32ToTaggedSignedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// checked_uint64_bounds

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedUint64BoundsTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckedUint64BoundsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            747,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            748,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        let index = GraphTest::parameter(this as *mut GraphTest, 0);
                                        let length = GraphTest::parameter(this as *mut GraphTest, 1);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_uint64_bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                            ),
                                            index,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 758, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 759, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_uint64_bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                            ),
                                            index,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 765, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 766, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT64_BOUNDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_uint64_bounds_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT64_BOUNDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckedUint64BoundsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckedUint64Bounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    746,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                746,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                746,
            ),
            UniquePtrRedundancyEliminationTestCheckedUint64BoundsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestCheckedUint64BoundsTest>>(TestFactoryImplVtable::<RedundancyEliminationTestCheckedUint64BoundsTest>::new_redundancy_elimination_test_checked_uint64_bounds_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckedUint64BoundsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT64_BOUNDS_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // checked_uint64_bounds
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedUint64BoundsTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedUint64BoundsTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedUint64BoundsTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedUint64BoundsTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedUint64BoundsTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedUint64BoundsTest),
    pub setup: unsafe fn(*mut RedundancyEliminationTestCheckedUint64BoundsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT64_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedUint64BoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestCheckedUint64BoundsTestVtable {
        destroy: RedundancyEliminationTestCheckedUint64BoundsTest::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestCheckedUint64BoundsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestCheckedUint64BoundsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// checked_uint64_to_int32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedUint64ToInt32Test {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckedUint64ToInt32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            775,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            776,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        let value = GraphTest::parameter(this as *mut GraphTest, 0);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_operator_3(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_uint64_to_int32(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 785, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 786, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_operator_3(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_uint64_to_int32(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 792, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 793, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT64_TO_INT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_uint64_to_int32_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT64_TO_INT32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckedUint64ToInt32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckedUint64ToInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    774,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                774,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                774,
            ),
            UniquePtrRedundancyEliminationTestCheckedUint64ToInt32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestCheckedUint64ToInt32Test>>(TestFactoryImplVtable::<RedundancyEliminationTestCheckedUint64ToInt32Test>::new_redundancy_elimination_test_checked_uint64_to_int32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckedUint64ToInt32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT64_TO_INT32_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // checked_uint64_to_int32
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedUint64ToInt32TestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedUint64ToInt32Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedUint64ToInt32Test),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedUint64ToInt32Test),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedUint64ToInt32Test),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedUint64ToInt32Test),
    pub setup: unsafe fn(*mut RedundancyEliminationTestCheckedUint64ToInt32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT64_TO_INT32_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedUint64ToInt32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestCheckedUint64ToInt32TestVtable {
        destroy: RedundancyEliminationTestCheckedUint64ToInt32Test::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestCheckedUint64ToInt32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestCheckedUint64ToInt32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// checked_uint64_to_tagged_signed

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedUint64ToTaggedSignedTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestCheckedUint64ToTaggedSignedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            802,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            803,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        let value = GraphTest::parameter(this as *mut GraphTest, 0);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_operator_3(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_uint64_to_tagged_signed(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 812, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 813, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_operator_3(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::checked_uint64_to_tagged_signed(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 819, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 820, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT64_TO_TAGGED_SIGNED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_checked_uint64_to_tagged_signed_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT64_TO_TAGGED_SIGNED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestCheckedUint64ToTaggedSignedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckedUint64ToTaggedSigned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    801,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                801,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                801,
            ),
            UniquePtrRedundancyEliminationTestCheckedUint64ToTaggedSignedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestCheckedUint64ToTaggedSignedTest>>(TestFactoryImplVtable::<RedundancyEliminationTestCheckedUint64ToTaggedSignedTest>::new_redundancy_elimination_test_checked_uint64_to_tagged_signed_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestCheckedUint64ToTaggedSignedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT64_TO_TAGGED_SIGNED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // checked_uint64_to_tagged_signed
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestCheckedUint64ToTaggedSignedTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestCheckedUint64ToTaggedSignedTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestCheckedUint64ToTaggedSignedTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestCheckedUint64ToTaggedSignedTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestCheckedUint64ToTaggedSignedTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestCheckedUint64ToTaggedSignedTest),
    pub setup:
        unsafe fn(*mut RedundancyEliminationTestCheckedUint64ToTaggedSignedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_CHECKED_UINT64_TO_TAGGED_SIGNED_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestCheckedUint64ToTaggedSignedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestCheckedUint64ToTaggedSignedTestVtable {
        destroy: RedundancyEliminationTestCheckedUint64ToTaggedSignedTest::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestCheckedUint64ToTaggedSignedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestCheckedUint64ToTaggedSignedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// speculative_number_equal

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            typer = Typer::construct(
                GraphTest::broker(this as *mut GraphTest),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::tick_counter(this as *mut GraphTest)
            )
        );
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            831,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            832,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        let lhs = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
                                        let rhs = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 1);
                                        let length =
                                            GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned31(), 2);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::check_bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 842, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 843, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::check_bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                            ),
                                            rhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 848, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r2.replacement()".as_ptr(),
                                                c"check2".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check2,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 849, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::speculative_number_equal(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                NumberOperationHint::SignedSmall,
                                            ),
                                            lhs,
                                            rhs,
                                            effect,
                                            control,
                                        );
                                        let cmp3 = effect;
                                        let r3 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            cmp3,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r3.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 856, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r3.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                rt::temp!(t, Matcher<NumberOperationHint>);
                                                rt::temp!(t_2, Matcher<*mut Node>);
                                                rt::temp!(t_3, Matcher<*mut Node>);
                                                rt::temp!(t_4, Matcher<*mut Node>);
                                                rt::temp!(t_5, Matcher<*mut Node>);
                                                rt::temp!(t_6, Matcher<*mut Node>);
                                                rt::temp!(t_7, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_7.p(), {
                                                    is_speculative_number_equal(
                                                        t_6.p(),
                                                        {
                                                            <Matcher<NumberOperationHint>>::construct_from_value(
                                                                t.p(),
                                                                NumberOperationHint::SignedSmall,
                                                            );
                                                            t.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), check1);
                                                            t_2.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), check2);
                                                            t_3.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_4.p(), __STATIC.p()
                                                            );
                                                            t_4.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_5.p(), __STATIC.p()
                                                            );
                                                            t_5.live()
                                                        },
                                                    );
                                                    t_6.live()
                                                });
                                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                    *mut Node,
                                                    *mut Node,
                                                    0,
                                                    MatcherCastImplNodePtrMatcherNode,
                                                >(
                                                    &raw mut gtest_ar,
                                                    t_7.live(),
                                                    c"r3.replacement()".as_ptr(),
                                                    &r3.replacement(),
                                                );
                                            }
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 859, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_EQUAL_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_number_equal_with_check_bounds_better_type_test_test_info()
{
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_EQUAL_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SpeculativeNumberEqualWithCheckBoundsBetterType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    829,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                829,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                829,
            ),
            UniquePtrRedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest,
                        >::new_redundancy_elimination_test_speculative_number_equal_with_check_bounds_better_type_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_EQUAL_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // speculative_number_equal
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_EQUAL_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE: rt::Const<
    (rt::VTable<RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTestVtable {
        destroy: RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsBetterTypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            typer = Typer::construct(
                GraphTest::broker(this as *mut GraphTest),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::tick_counter(this as *mut GraphTest)
            )
        );
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            867,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            868,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        let lhs = GraphTest::parameter_type(
                                            this as *mut GraphTest,
                                            Type::unsigned_small(),
                                            0,
                                        );
                                        let rhs = GraphTest::parameter_type(
                                            this as *mut GraphTest,
                                            Type::unsigned_small(),
                                            1,
                                        );
                                        let length =
                                            GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned31(), 2);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::check_bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 878, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 879, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::check_bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                            ),
                                            rhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 884, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r2.replacement()".as_ptr(),
                                                c"check2".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check2,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 885, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::speculative_number_equal(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                NumberOperationHint::SignedSmall,
                                            ),
                                            lhs,
                                            rhs,
                                            effect,
                                            control,
                                        );
                                        let cmp3 = effect;
                                        let r3 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            cmp3,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r3.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 892, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r3.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                rt::temp!(t, Matcher<NumberOperationHint>);
                                                rt::temp!(t_2, Matcher<*mut Node>);
                                                rt::temp!(t_3, Matcher<*mut Node>);
                                                rt::temp!(t_4, Matcher<*mut Node>);
                                                rt::temp!(t_5, Matcher<*mut Node>);
                                                rt::temp!(t_6, Matcher<*mut Node>);
                                                rt::temp!(t_7, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_7.p(), {
                                                    is_speculative_number_equal(
                                                        t_6.p(),
                                                        {
                                                            <Matcher<NumberOperationHint>>::construct_from_value(
                                                                t.p(),
                                                                NumberOperationHint::SignedSmall,
                                                            );
                                                            t.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), lhs);
                                                            t_2.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), rhs);
                                                            t_3.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_4.p(), __STATIC.p()
                                                            );
                                                            t_4.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_5.p(), __STATIC.p()
                                                            );
                                                            t_5.live()
                                                        },
                                                    );
                                                    t_6.live()
                                                });
                                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                    *mut Node,
                                                    *mut Node,
                                                    0,
                                                    MatcherCastImplNodePtrMatcherNode,
                                                >(
                                                    &raw mut gtest_ar,
                                                    t_7.live(),
                                                    c"r3.replacement()".as_ptr(),
                                                    &r3.replacement(),
                                                );
                                            }
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 895, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_EQUAL_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_number_equal_with_check_bounds_same_type_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_EQUAL_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SpeculativeNumberEqualWithCheckBoundsSameType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    865,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                865,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                865,
            ),
            UniquePtrRedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest,
                        >::new_redundancy_elimination_test_speculative_number_equal_with_check_bounds_same_type_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_EQUAL_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_EQUAL_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTestVtable {
        destroy: RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestSpeculativeNumberEqualWithCheckBoundsSameTypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// speculative_number_less_than

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            typer = Typer::construct(
                GraphTest::broker(this as *mut GraphTest),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::tick_counter(this as *mut GraphTest)
            )
        );
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            906,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            907,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        let lhs = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
                                        let rhs = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 1);
                                        let length =
                                            GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned31(), 2);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::check_bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 917, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 918, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::check_bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                            ),
                                            rhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 923, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r2.replacement()".as_ptr(),
                                                c"check2".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check2,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 924, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::speculative_number_less_than(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                NumberOperationHint::SignedSmall,
                                            ),
                                            lhs,
                                            rhs,
                                            effect,
                                            control,
                                        );
                                        let cmp3 = effect;
                                        let r3 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            cmp3,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r3.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 931, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r3.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                rt::temp!(t, Matcher<NumberOperationHint>);
                                                rt::temp!(t_2, Matcher<*mut Node>);
                                                rt::temp!(t_3, Matcher<*mut Node>);
                                                rt::temp!(t_4, Matcher<*mut Node>);
                                                rt::temp!(t_5, Matcher<*mut Node>);
                                                rt::temp!(t_6, Matcher<*mut Node>);
                                                rt::temp!(t_7, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_7.p(), {
                                                    is_speculative_number_less_than(
                                                        t_6.p(),
                                                        {
                                                            <Matcher<NumberOperationHint>>::construct_from_value(
                                                                t.p(),
                                                                NumberOperationHint::SignedSmall,
                                                            );
                                                            t.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), check1);
                                                            t_2.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), check2);
                                                            t_3.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_4.p(), __STATIC.p()
                                                            );
                                                            t_4.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_5.p(), __STATIC.p()
                                                            );
                                                            t_5.live()
                                                        },
                                                    );
                                                    t_6.live()
                                                });
                                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                    *mut Node,
                                                    *mut Node,
                                                    0,
                                                    MatcherCastImplNodePtrMatcherNode,
                                                >(
                                                    &raw mut gtest_ar,
                                                    t_7.live(),
                                                    c"r3.replacement()".as_ptr(),
                                                    &r3.replacement(),
                                                );
                                            }
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 934, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_number_less_than_with_check_bounds_better_type_test_test_info()
 {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SpeculativeNumberLessThanWithCheckBoundsBetterType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    904,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                904,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                904,
            ),
            UniquePtrRedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest,
                    >::new_redundancy_elimination_test_speculative_number_less_than_with_check_bounds_better_type_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) = &raw const REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // speculative_number_less_than
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE:
    rt::Const<(rt::VTable<RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTestVtable {
            destroy: RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest::destroy,
            delete: |p0| unsafe {
                RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsBetterTypeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            typer = Typer::construct(
                GraphTest::broker(this as *mut GraphTest),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::tick_counter(this as *mut GraphTest)
            )
        );
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            942,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            943,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        let lhs = GraphTest::parameter_type(
                                            this as *mut GraphTest,
                                            Type::unsigned_small(),
                                            0,
                                        );
                                        let rhs = GraphTest::parameter_type(
                                            this as *mut GraphTest,
                                            Type::unsigned_small(),
                                            1,
                                        );
                                        let length =
                                            GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned31(), 2);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::check_bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 953, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 954, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::check_bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                            ),
                                            rhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 959, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r2.replacement()".as_ptr(),
                                                c"check2".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check2,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 960, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::speculative_number_less_than(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                NumberOperationHint::SignedSmall,
                                            ),
                                            lhs,
                                            rhs,
                                            effect,
                                            control,
                                        );
                                        let cmp3 = effect;
                                        let r3 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            cmp3,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r3.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 967, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r3.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                rt::temp!(t, Matcher<NumberOperationHint>);
                                                rt::temp!(t_2, Matcher<*mut Node>);
                                                rt::temp!(t_3, Matcher<*mut Node>);
                                                rt::temp!(t_4, Matcher<*mut Node>);
                                                rt::temp!(t_5, Matcher<*mut Node>);
                                                rt::temp!(t_6, Matcher<*mut Node>);
                                                rt::temp!(t_7, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_7.p(), {
                                                    is_speculative_number_less_than(
                                                        t_6.p(),
                                                        {
                                                            <Matcher<NumberOperationHint>>::construct_from_value(
                                                                t.p(),
                                                                NumberOperationHint::SignedSmall,
                                                            );
                                                            t.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), lhs);
                                                            t_2.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), rhs);
                                                            t_3.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_4.p(), __STATIC.p()
                                                            );
                                                            t_4.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_5.p(), __STATIC.p()
                                                            );
                                                            t_5.live()
                                                        },
                                                    );
                                                    t_6.live()
                                                });
                                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                    *mut Node,
                                                    *mut Node,
                                                    0,
                                                    MatcherCastImplNodePtrMatcherNode,
                                                >(
                                                    &raw mut gtest_ar,
                                                    t_7.live(),
                                                    c"r3.replacement()".as_ptr(),
                                                    &r3.replacement(),
                                                );
                                            }
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 970, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_number_less_than_with_check_bounds_same_type_test_test_info()
 {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SpeculativeNumberLessThanWithCheckBoundsSameType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    940,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                940,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                940,
            ),
            UniquePtrRedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest,
                    >::new_redundancy_elimination_test_speculative_number_less_than_with_check_bounds_same_type_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE: rt::Const<
    (rt::VTable<RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTestVtable {
        destroy: RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestSpeculativeNumberLessThanWithCheckBoundsSameTypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// speculative_number_less_than_or_equal

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            typer = Typer::construct(
                GraphTest::broker(this as *mut GraphTest),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::tick_counter(this as *mut GraphTest)
            )
        );
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            981,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            982,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        let lhs = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
                                        let rhs = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 1);
                                        let length =
                                            GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned31(), 2);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::check_bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 992, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 993, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::check_bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                            ),
                                            rhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 998, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r2.replacement()".as_ptr(),
                                                c"check2".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check2,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 999, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::speculative_number_less_than_or_equal(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                NumberOperationHint::SignedSmall,
                                            ),
                                            lhs,
                                            rhs,
                                            effect,
                                            control,
                                        );
                                        let cmp3 = effect;
                                        let r3 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            cmp3,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r3.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 1006, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r3.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                rt::temp!(t, Matcher<NumberOperationHint>);
                                                rt::temp!(t_2, Matcher<*mut Node>);
                                                rt::temp!(t_3, Matcher<*mut Node>);
                                                rt::temp!(t_4, Matcher<*mut Node>);
                                                rt::temp!(t_5, Matcher<*mut Node>);
                                                rt::temp!(t_6, Matcher<*mut Node>);
                                                rt::temp!(t_7, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_7.p(), {
                                                    is_speculative_number_less_than_or_equal(
                                                        t_6.p(),
                                                        {
                                                            <Matcher<NumberOperationHint>>::construct_from_value(
                                                                t.p(),
                                                                NumberOperationHint::SignedSmall,
                                                            );
                                                            t.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), check1);
                                                            t_2.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), check2);
                                                            t_3.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_4.p(), __STATIC.p()
                                                            );
                                                            t_4.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_5.p(), __STATIC.p()
                                                            );
                                                            t_5.live()
                                                        },
                                                    );
                                                    t_6.live()
                                                });
                                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                    *mut Node,
                                                    *mut Node,
                                                    0,
                                                    MatcherCastImplNodePtrMatcherNode,
                                                >(
                                                    &raw mut gtest_ar,
                                                    t_7.live(),
                                                    c"r3.replacement()".as_ptr(),
                                                    &r3.replacement(),
                                                );
                                            }
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1009, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_number_less_than_or_equal_with_check_bounds_better_type_test_test_info()
 {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SpeculativeNumberLessThanOrEqualWithCheckBoundsBetterType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    979,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                979,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                979,
            ),
            UniquePtrRedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest>>(TestFactoryImplVtable::<RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest>::new_redundancy_elimination_test_speculative_number_less_than_or_equal_with_check_bounds_better_type_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) = &raw const REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // speculative_number_less_than_or_equal
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest),
    pub tear_down:
        unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest),
    pub test_body:
        unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE: rt::Const<(rt::VTable<RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTestVtable { destroy: RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest::destroy, delete: |p0| unsafe {
        RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsBetterTypeTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            typer = Typer::construct(
                GraphTest::broker(this as *mut GraphTest),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::tick_counter(this as *mut GraphTest)
            )
        );
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            1017,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            1018,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        let lhs = GraphTest::parameter_type(
                                            this as *mut GraphTest,
                                            Type::unsigned_small(),
                                            0,
                                        );
                                        let rhs = GraphTest::parameter_type(
                                            this as *mut GraphTest,
                                            Type::unsigned_small(),
                                            1,
                                        );
                                        let length =
                                            GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned31(), 2);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::check_bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 1028, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1029, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::check_bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                            ),
                                            rhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 1034, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r2.replacement()".as_ptr(),
                                                c"check2".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check2,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1035, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::speculative_number_less_than_or_equal(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                NumberOperationHint::SignedSmall,
                                            ),
                                            lhs,
                                            rhs,
                                            effect,
                                            control,
                                        );
                                        let cmp3 = effect;
                                        let r3 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            cmp3,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r3.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 1042, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r3.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                rt::temp!(t, Matcher<NumberOperationHint>);
                                                rt::temp!(t_2, Matcher<*mut Node>);
                                                rt::temp!(t_3, Matcher<*mut Node>);
                                                rt::temp!(t_4, Matcher<*mut Node>);
                                                rt::temp!(t_5, Matcher<*mut Node>);
                                                rt::temp!(t_6, Matcher<*mut Node>);
                                                rt::temp!(t_7, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_7.p(), {
                                                    is_speculative_number_less_than_or_equal(
                                                        t_6.p(),
                                                        {
                                                            <Matcher<NumberOperationHint>>::construct_from_value(
                                                                t.p(),
                                                                NumberOperationHint::SignedSmall,
                                                            );
                                                            t.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), lhs);
                                                            t_2.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), rhs);
                                                            t_3.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_4.p(), __STATIC.p()
                                                            );
                                                            t_4.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_5.p(), __STATIC.p()
                                                            );
                                                            t_5.live()
                                                        },
                                                    );
                                                    t_6.live()
                                                });
                                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                    *mut Node,
                                                    *mut Node,
                                                    0,
                                                    MatcherCastImplNodePtrMatcherNode,
                                                >(
                                                    &raw mut gtest_ar,
                                                    t_7.live(),
                                                    c"r3.replacement()".as_ptr(),
                                                    &r3.replacement(),
                                                );
                                            }
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1045, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_number_less_than_or_equal_with_check_bounds_same_type_test_test_info()
 {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SpeculativeNumberLessThanOrEqualWithCheckBoundsSameType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1015,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1015,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1015,
            ),
            UniquePtrRedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest>>(TestFactoryImplVtable::<RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest>::new_redundancy_elimination_test_speculative_number_less_than_or_equal_with_check_bounds_same_type_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) = &raw const REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_LESS_THAN_OR_EQUAL_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE:
    rt::Const<(rt::VTable<RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTestVtable {
            destroy: RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest::destroy,
            delete: |p0| unsafe {
                RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RedundancyEliminationTestSpeculativeNumberLessThanOrEqualWithCheckBoundsSameTypeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

// -----------------------------------------------------------------------------
// speculative_number_add

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            typer = Typer::construct(
                GraphTest::broker(this as *mut GraphTest),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::tick_counter(this as *mut GraphTest)
            )
        );
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback_done = false;
            while !feedback_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            1056,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<9>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback_done {
                        for hint in rt::values_in(NUMBER_OPERATION_HINTS.p()) {
                            let mut hint_done = false;
                            while !hint_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            1057,
                                            Message::shl_3::<NumberOperationHint>(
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
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !hint_done {
                                        let lhs = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
                                        let rhs = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 1);
                                        let length =
                                            GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned31(), 2);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::check_bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback,
                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 1067, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1068, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::speculative_number_add(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                hint,
                                            ),
                                            lhs,
                                            rhs,
                                            effect,
                                            control,
                                        );
                                        let add2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            add2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 1073, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                rt::temp!(t, Matcher<NumberOperationHint>);
                                                rt::temp!(t_2, Matcher<*mut Node>);
                                                rt::temp!(t_3, Matcher<*mut Node>);
                                                rt::temp!(t_4, Matcher<*mut Node>);
                                                rt::temp!(t_5, Matcher<*mut Node>);
                                                rt::temp!(t_6, Matcher<*mut Node>);
                                                rt::temp!(t_7, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_7.p(), {
                                                    is_speculative_number_add(
                                                        t_6.p(),
                                                        {
                                                            <Matcher<NumberOperationHint>>::construct_from_value(
                                                                t.p(),
                                                                hint,
                                                            );
                                                            t.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), check1);
                                                            t_2.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), rhs);
                                                            t_3.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_4.p(), __STATIC.p()
                                                            );
                                                            t_4.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_5.p(), __STATIC.p()
                                                            );
                                                            t_5.live()
                                                        },
                                                    );
                                                    t_6.live()
                                                });
                                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                    *mut Node,
                                                    *mut Node,
                                                    0,
                                                    MatcherCastImplNodePtrMatcherNode,
                                                >(
                                                    &raw mut gtest_ar,
                                                    t_7.live(),
                                                    c"r2.replacement()".as_ptr(),
                                                    &r2.replacement(),
                                                );
                                            }
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1075, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        hint_done = true;
                                    }
                                }
                            }
                        }
                        feedback_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_ADD_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_number_add_with_check_bounds_better_type_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_ADD_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SpeculativeNumberAddWithCheckBoundsBetterType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1054,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1054,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1054,
            ),
            UniquePtrRedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest,
                        >::new_redundancy_elimination_test_speculative_number_add_with_check_bounds_better_type_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_ADD_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // speculative_number_add
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_ADD_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTestVtable {
        destroy: RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsBetterTypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            typer = Typer::construct(
                GraphTest::broker(this as *mut GraphTest),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::tick_counter(this as *mut GraphTest)
            )
        );
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback_done = false;
            while !feedback_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            1082,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<9>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback_done {
                        for hint in rt::values_in(NUMBER_OPERATION_HINTS.p()) {
                            let mut hint_done = false;
                            while !hint_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            1083,
                                            Message::shl_3::<NumberOperationHint>(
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
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !hint_done {
                                        let lhs = GraphTest::parameter_type(
                                            this as *mut GraphTest,
                                            Type::range_f64(
                                                42.0,
                                                42.0,
                                                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                                                ),
                                            ),
                                            0,
                                        );
                                        let rhs = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
                                        let length =
                                            GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned31(), 1);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::check_bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback,
                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 1093, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1094, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::speculative_number_add(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                hint,
                                            ),
                                            lhs,
                                            rhs,
                                            effect,
                                            control,
                                        );
                                        let add2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            add2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 1099, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                rt::temp!(t, Matcher<NumberOperationHint>);
                                                rt::temp!(t_2, Matcher<*mut Node>);
                                                rt::temp!(t_3, Matcher<*mut Node>);
                                                rt::temp!(t_4, Matcher<*mut Node>);
                                                rt::temp!(t_5, Matcher<*mut Node>);
                                                rt::temp!(t_6, Matcher<*mut Node>);
                                                rt::temp!(t_7, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_7.p(), {
                                                    is_speculative_number_add(
                                                        t_6.p(),
                                                        {
                                                            <Matcher<NumberOperationHint>>::construct_from_value(
                                                                t.p(),
                                                                hint,
                                                            );
                                                            t.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), lhs);
                                                            t_2.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), rhs);
                                                            t_3.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_4.p(), __STATIC.p()
                                                            );
                                                            t_4.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_5.p(), __STATIC.p()
                                                            );
                                                            t_5.live()
                                                        },
                                                    );
                                                    t_6.live()
                                                });
                                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                    *mut Node,
                                                    *mut Node,
                                                    0,
                                                    MatcherCastImplNodePtrMatcherNode,
                                                >(
                                                    &raw mut gtest_ar,
                                                    t_7.live(),
                                                    c"r2.replacement()".as_ptr(),
                                                    &r2.replacement(),
                                                );
                                            }
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1101, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        hint_done = true;
                                    }
                                }
                            }
                        }
                        feedback_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_ADD_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_number_add_with_check_bounds_same_type_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_ADD_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SpeculativeNumberAddWithCheckBoundsSameType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1080,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1080,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1080,
            ),
            UniquePtrRedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest>>(TestFactoryImplVtable::<RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest>::new_redundancy_elimination_test_speculative_number_add_with_check_bounds_same_type_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_ADD_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_ADD_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTestVtable {
        destroy: RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestSpeculativeNumberAddWithCheckBoundsSameTypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// speculative_number_subtract

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            typer = Typer::construct(
                GraphTest::broker(this as *mut GraphTest),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::tick_counter(this as *mut GraphTest)
            )
        );
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback_done = false;
            while !feedback_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            1112,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<9>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback_done {
                        for hint in rt::values_in(NUMBER_OPERATION_HINTS.p()) {
                            let mut hint_done = false;
                            while !hint_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            1113,
                                            Message::shl_3::<NumberOperationHint>(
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
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !hint_done {
                                        let lhs = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
                                        let rhs = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 1);
                                        let length =
                                            GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned31(), 2);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::check_bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback,
                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 1123, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1124, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::speculative_number_subtract(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                hint,
                                            ),
                                            lhs,
                                            rhs,
                                            effect,
                                            control,
                                        );
                                        let subtract2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            subtract2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 1130, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                rt::temp!(t, Matcher<NumberOperationHint>);
                                                rt::temp!(t_2, Matcher<*mut Node>);
                                                rt::temp!(t_3, Matcher<*mut Node>);
                                                rt::temp!(t_4, Matcher<*mut Node>);
                                                rt::temp!(t_5, Matcher<*mut Node>);
                                                rt::temp!(t_6, Matcher<*mut Node>);
                                                rt::temp!(t_7, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_7.p(), {
                                                    is_speculative_number_subtract(
                                                        t_6.p(),
                                                        {
                                                            <Matcher<NumberOperationHint>>::construct_from_value(
                                                                t.p(),
                                                                hint,
                                                            );
                                                            t.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), check1);
                                                            t_2.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), rhs);
                                                            t_3.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_4.p(), __STATIC.p()
                                                            );
                                                            t_4.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_5.p(), __STATIC.p()
                                                            );
                                                            t_5.live()
                                                        },
                                                    );
                                                    t_6.live()
                                                });
                                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                    *mut Node,
                                                    *mut Node,
                                                    0,
                                                    MatcherCastImplNodePtrMatcherNode,
                                                >(
                                                    &raw mut gtest_ar,
                                                    t_7.live(),
                                                    c"r2.replacement()".as_ptr(),
                                                    &r2.replacement(),
                                                );
                                            }
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1132, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        hint_done = true;
                                    }
                                }
                            }
                        }
                        feedback_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_SUBTRACT_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_number_subtract_with_check_bounds_better_type_test_test_info()
 {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_SUBTRACT_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SpeculativeNumberSubtractWithCheckBoundsBetterType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1110,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1110,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1110,
            ),
            UniquePtrRedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest,
                    >::new_redundancy_elimination_test_speculative_number_subtract_with_check_bounds_better_type_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_SUBTRACT_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // speculative_number_subtract
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_SUBTRACT_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE:
    rt::Const<(rt::VTable<RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTestVtable {
            destroy: RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest::destroy,
            delete: |p0| unsafe {
                RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsBetterTypeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            typer = Typer::construct(
                GraphTest::broker(this as *mut GraphTest),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::tick_counter(this as *mut GraphTest)
            )
        );
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback_done = false;
            while !feedback_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            1140,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<9>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback_done {
                        for hint in rt::values_in(NUMBER_OPERATION_HINTS.p()) {
                            let mut hint_done = false;
                            while !hint_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            1141,
                                            Message::shl_3::<NumberOperationHint>(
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
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !hint_done {
                                        let lhs = GraphTest::parameter_type(
                                            this as *mut GraphTest,
                                            Type::range_f64(
                                                42.0,
                                                42.0,
                                                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                                                ),
                                            ),
                                            0,
                                        );
                                        let rhs = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
                                        let length =
                                            GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned31(), 1);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::check_bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback,
                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 1151, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1152, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::speculative_number_subtract(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                hint,
                                            ),
                                            lhs,
                                            rhs,
                                            effect,
                                            control,
                                        );
                                        let subtract2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            subtract2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 1158, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                rt::temp!(t, Matcher<NumberOperationHint>);
                                                rt::temp!(t_2, Matcher<*mut Node>);
                                                rt::temp!(t_3, Matcher<*mut Node>);
                                                rt::temp!(t_4, Matcher<*mut Node>);
                                                rt::temp!(t_5, Matcher<*mut Node>);
                                                rt::temp!(t_6, Matcher<*mut Node>);
                                                rt::temp!(t_7, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_7.p(), {
                                                    is_speculative_number_subtract(
                                                        t_6.p(),
                                                        {
                                                            <Matcher<NumberOperationHint>>::construct_from_value(
                                                                t.p(),
                                                                hint,
                                                            );
                                                            t.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), lhs);
                                                            t_2.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), rhs);
                                                            t_3.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_4.p(), __STATIC.p()
                                                            );
                                                            t_4.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_5.p(), __STATIC.p()
                                                            );
                                                            t_5.live()
                                                        },
                                                    );
                                                    t_6.live()
                                                });
                                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                    *mut Node,
                                                    *mut Node,
                                                    0,
                                                    MatcherCastImplNodePtrMatcherNode,
                                                >(
                                                    &raw mut gtest_ar,
                                                    t_7.live(),
                                                    c"r2.replacement()".as_ptr(),
                                                    &r2.replacement(),
                                                );
                                            }
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1160, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        hint_done = true;
                                    }
                                }
                            }
                        }
                        feedback_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_SUBTRACT_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_number_subtract_with_check_bounds_same_type_test_test_info()
{
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_SUBTRACT_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SpeculativeNumberSubtractWithCheckBoundsSameType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1138,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1138,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1138,
            ),
            UniquePtrRedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest,
                    >::new_redundancy_elimination_test_speculative_number_subtract_with_check_bounds_same_type_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_SUBTRACT_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_NUMBER_SUBTRACT_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE: rt::Const<
    (rt::VTable<RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTestVtable {
        destroy: RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestSpeculativeNumberSubtractWithCheckBoundsSameTypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// speculative_small_integer_add

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            typer = Typer::construct(
                GraphTest::broker(this as *mut GraphTest),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::tick_counter(this as *mut GraphTest)
            )
        );
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback_done = false;
            while !feedback_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            1171,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<9>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback_done {
                        for hint in rt::values_in(NUMBER_OPERATION_HINTS.p()) {
                            let mut hint_done = false;
                            while !hint_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            1172,
                                            Message::shl_3::<NumberOperationHint>(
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
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !hint_done {
                                        let lhs = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
                                        let rhs = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 1);
                                        let length =
                                            GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned31(), 2);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::check_bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback,
                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 1182, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1183, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::speculative_small_integer_add(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                hint,
                                            ),
                                            lhs,
                                            rhs,
                                            effect,
                                            control,
                                        );
                                        let add2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            add2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 1189, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                rt::temp!(t, Matcher<NumberOperationHint>);
                                                rt::temp!(t_2, Matcher<*mut Node>);
                                                rt::temp!(t_3, Matcher<*mut Node>);
                                                rt::temp!(t_4, Matcher<*mut Node>);
                                                rt::temp!(t_5, Matcher<*mut Node>);
                                                rt::temp!(t_6, Matcher<*mut Node>);
                                                rt::temp!(t_7, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_7.p(), {
                                                    is_speculative_small_integer_add(
                                                        t_6.p(),
                                                        {
                                                            <Matcher<NumberOperationHint>>::construct_from_value(
                                                                t.p(),
                                                                hint,
                                                            );
                                                            t.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), check1);
                                                            t_2.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), rhs);
                                                            t_3.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_4.p(), __STATIC.p()
                                                            );
                                                            t_4.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_5.p(), __STATIC.p()
                                                            );
                                                            t_5.live()
                                                        },
                                                    );
                                                    t_6.live()
                                                });
                                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                    *mut Node,
                                                    *mut Node,
                                                    0,
                                                    MatcherCastImplNodePtrMatcherNode,
                                                >(
                                                    &raw mut gtest_ar,
                                                    t_7.live(),
                                                    c"r2.replacement()".as_ptr(),
                                                    &r2.replacement(),
                                                );
                                            }
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1191, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        hint_done = true;
                                    }
                                }
                            }
                        }
                        feedback_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_ADD_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_small_integer_add_with_check_bounds_better_type_test_test_info()
 {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_ADD_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SpeculativeSmallIntegerAddWithCheckBoundsBetterType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1169,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1169,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1169,
            ),
            UniquePtrRedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest,
                    >::new_redundancy_elimination_test_speculative_small_integer_add_with_check_bounds_better_type_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) = &raw const REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_ADD_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // speculative_small_integer_add
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_ADD_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE:
    rt::Const<(rt::VTable<RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTestVtable {
            destroy: RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest::destroy,
            delete: |p0| unsafe {
                RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsBetterTypeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            typer = Typer::construct(
                GraphTest::broker(this as *mut GraphTest),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::tick_counter(this as *mut GraphTest)
            )
        );
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback_done = false;
            while !feedback_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            1199,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<9>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback_done {
                        for hint in rt::values_in(NUMBER_OPERATION_HINTS.p()) {
                            let mut hint_done = false;
                            while !hint_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            1200,
                                            Message::shl_3::<NumberOperationHint>(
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
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !hint_done {
                                        let lhs = GraphTest::parameter_type(
                                            this as *mut GraphTest,
                                            Type::range_f64(
                                                42.0,
                                                42.0,
                                                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                                                ),
                                            ),
                                            0,
                                        );
                                        let rhs = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
                                        let length =
                                            GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned31(), 1);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::check_bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback,
                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 1210, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1211, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::speculative_small_integer_add(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                hint,
                                            ),
                                            lhs,
                                            rhs,
                                            effect,
                                            control,
                                        );
                                        let add2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            add2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 1217, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                rt::temp!(t, Matcher<NumberOperationHint>);
                                                rt::temp!(t_2, Matcher<*mut Node>);
                                                rt::temp!(t_3, Matcher<*mut Node>);
                                                rt::temp!(t_4, Matcher<*mut Node>);
                                                rt::temp!(t_5, Matcher<*mut Node>);
                                                rt::temp!(t_6, Matcher<*mut Node>);
                                                rt::temp!(t_7, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_7.p(), {
                                                    is_speculative_small_integer_add(
                                                        t_6.p(),
                                                        {
                                                            <Matcher<NumberOperationHint>>::construct_from_value(
                                                                t.p(),
                                                                hint,
                                                            );
                                                            t.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), lhs);
                                                            t_2.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), rhs);
                                                            t_3.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_4.p(), __STATIC.p()
                                                            );
                                                            t_4.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_5.p(), __STATIC.p()
                                                            );
                                                            t_5.live()
                                                        },
                                                    );
                                                    t_6.live()
                                                });
                                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                    *mut Node,
                                                    *mut Node,
                                                    0,
                                                    MatcherCastImplNodePtrMatcherNode,
                                                >(
                                                    &raw mut gtest_ar,
                                                    t_7.live(),
                                                    c"r2.replacement()".as_ptr(),
                                                    &r2.replacement(),
                                                );
                                            }
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1219, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        hint_done = true;
                                    }
                                }
                            }
                        }
                        feedback_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_ADD_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_small_integer_add_with_check_bounds_same_type_test_test_info()
 {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_ADD_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SpeculativeSmallIntegerAddWithCheckBoundsSameType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1197,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1197,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1197,
            ),
            UniquePtrRedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest,
                    >::new_redundancy_elimination_test_speculative_small_integer_add_with_check_bounds_same_type_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_ADD_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_ADD_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE:
    rt::Const<(rt::VTable<RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTestVtable {
            destroy: RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest::destroy,
            delete: |p0| unsafe {
                RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RedundancyEliminationTestSpeculativeSmallIntegerAddWithCheckBoundsSameTypeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

// -----------------------------------------------------------------------------
// speculative_small_integer_subtract

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            typer = Typer::construct(
                GraphTest::broker(this as *mut GraphTest),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::tick_counter(this as *mut GraphTest)
            )
        );
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback_done = false;
            while !feedback_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            1230,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<9>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback_done {
                        for hint in rt::values_in(NUMBER_OPERATION_HINTS.p()) {
                            let mut hint_done = false;
                            while !hint_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            1231,
                                            Message::shl_3::<NumberOperationHint>(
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
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !hint_done {
                                        let lhs = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
                                        let rhs = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 1);
                                        let length =
                                            GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned31(), 2);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::check_bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback,
                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 1241, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1242, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::speculative_small_integer_subtract(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                hint,
                                            ),
                                            lhs,
                                            rhs,
                                            effect,
                                            control,
                                        );
                                        let subtract2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            subtract2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 1248, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                rt::temp!(t, Matcher<NumberOperationHint>);
                                                rt::temp!(t_2, Matcher<*mut Node>);
                                                rt::temp!(t_3, Matcher<*mut Node>);
                                                rt::temp!(t_4, Matcher<*mut Node>);
                                                rt::temp!(t_5, Matcher<*mut Node>);
                                                rt::temp!(t_6, Matcher<*mut Node>);
                                                rt::temp!(t_7, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_7.p(), {
                                                    is_speculative_small_integer_subtract(
                                                        t_6.p(),
                                                        {
                                                            <Matcher<NumberOperationHint>>::construct_from_value(
                                                                t.p(),
                                                                hint,
                                                            );
                                                            t.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), check1);
                                                            t_2.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), rhs);
                                                            t_3.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_4.p(), __STATIC.p()
                                                            );
                                                            t_4.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_5.p(), __STATIC.p()
                                                            );
                                                            t_5.live()
                                                        },
                                                    );
                                                    t_6.live()
                                                });
                                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                    *mut Node,
                                                    *mut Node,
                                                    0,
                                                    MatcherCastImplNodePtrMatcherNode,
                                                >(
                                                    &raw mut gtest_ar,
                                                    t_7.live(),
                                                    c"r2.replacement()".as_ptr(),
                                                    &r2.replacement(),
                                                );
                                            }
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1250, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        hint_done = true;
                                    }
                                }
                            }
                        }
                        feedback_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_SUBTRACT_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_small_integer_subtract_with_check_bounds_better_type_test_test_info()
 {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_SUBTRACT_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SpeculativeSmallIntegerSubtractWithCheckBoundsBetterType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1228,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1228,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1228,
            ),
            UniquePtrRedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest>>(TestFactoryImplVtable::<RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest>::new_redundancy_elimination_test_speculative_small_integer_subtract_with_check_bounds_better_type_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) = &raw const REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_SUBTRACT_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // speculative_small_integer_subtract
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest),
    pub tear_down:
        unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest),
    pub test_body:
        unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_SUBTRACT_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE:
    rt::Const<
        (rt::VTable<RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTestVtable>,),
    > = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTestVtable {
        destroy: RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsBetterTypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            typer = Typer::construct(
                GraphTest::broker(this as *mut GraphTest),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::tick_counter(this as *mut GraphTest)
            )
        );
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback_done = false;
            while !feedback_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            1258,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<9>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback_done {
                        for hint in rt::values_in(NUMBER_OPERATION_HINTS.p()) {
                            let mut hint_done = false;
                            while !hint_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            1259,
                                            Message::shl_3::<NumberOperationHint>(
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
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !hint_done {
                                        let lhs = GraphTest::parameter_type(
                                            this as *mut GraphTest,
                                            Type::range_f64(
                                                42.0,
                                                42.0,
                                                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                                                ),
                                            ),
                                            0,
                                        );
                                        let rhs = GraphTest::parameter_type(this as *mut GraphTest, Type::any(), 0);
                                        let length =
                                            GraphTest::parameter_type(this as *mut GraphTest, Type::unsigned31(), 1);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::check_bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback,
                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r1.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 1269, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1270, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        effect = TFGraph::new_node_node_node_node_16(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::speculative_small_integer_subtract(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                hint,
                                            ),
                                            lhs,
                                            rhs,
                                            effect,
                                            control,
                                        );
                                        let subtract2 = effect;
                                        let r2 = RedundancyEliminationTest::reduce(
                                            this as *mut RedundancyEliminationTest,
                                            subtract2,
                                        );
                                        {
                                            rt::scoped!(
                                                AssertionResultExpectation,
                                                gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 1276, <basic_string<i8>>::to_string_view({
                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                rt::temp!(t, Matcher<NumberOperationHint>);
                                                rt::temp!(t_2, Matcher<*mut Node>);
                                                rt::temp!(t_3, Matcher<*mut Node>);
                                                rt::temp!(t_4, Matcher<*mut Node>);
                                                rt::temp!(t_5, Matcher<*mut Node>);
                                                rt::temp!(t_6, Matcher<*mut Node>);
                                                rt::temp!(t_7, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_7.p(), {
                                                    is_speculative_small_integer_subtract(
                                                        t_6.p(),
                                                        {
                                                            <Matcher<NumberOperationHint>>::construct_from_value(
                                                                t.p(),
                                                                hint,
                                                            );
                                                            t.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), lhs);
                                                            t_2.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), rhs);
                                                            t_3.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_4.p(), __STATIC.p()
                                                            );
                                                            t_4.live()
                                                        },
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *const AnythingMatcher,
                                                                *const AnythingMatcher,
                                                                (),
                                                            >(
                                                                t_5.p(), __STATIC.p()
                                                            );
                                                            t_5.live()
                                                        },
                                                    );
                                                    t_6.live()
                                                });
                                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                    *mut Node,
                                                    *mut Node,
                                                    0,
                                                    MatcherCastImplNodePtrMatcherNode,
                                                >(
                                                    &raw mut gtest_ar,
                                                    t_7.live(),
                                                    c"r2.replacement()".as_ptr(),
                                                    &r2.replacement(),
                                                );
                                            }
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t, Message);
                                                    rt::temp!(t_2, AssertHelper);
                                                    Message::construct(t.p());
                                                    let a = t.live() as *const Message;
                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1278, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                        hint_done = true;
                                    }
                                }
                            }
                        }
                        feedback_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_SUBTRACT_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_small_integer_subtract_with_check_bounds_same_type_test_test_info()
 {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_SUBTRACT_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SpeculativeSmallIntegerSubtractWithCheckBoundsSameType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1256,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1256,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1256,
            ),
            UniquePtrRedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest>>(TestFactoryImplVtable::<RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest>::new_redundancy_elimination_test_speculative_small_integer_subtract_with_check_bounds_same_type_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) = &raw const REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_SUBTRACT_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_SMALL_INTEGER_SUBTRACT_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE:
    rt::Const<(rt::VTable<RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTestVtable {
            destroy: RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest::destroy,
            delete: |p0| unsafe {
                RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RedundancyEliminationTestSpeculativeSmallIntegerSubtractWithCheckBoundsSameTypeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

// -----------------------------------------------------------------------------
// speculative_to_number

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            typer = Typer::construct(
                GraphTest::broker(this as *mut GraphTest),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::tick_counter(this as *mut GraphTest)
            )
        );
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            1289,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            1290,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        for hint in rt::values_in(NUMBER_OPERATION_HINTS.p()) {
                                            let mut hint_done = false;
                                            while !hint_done {
                                                {
                                                    rt::local!(gtest_trace_3, ScopedTrace);
                                                    {
                                                        rt::temp!(t, Message);
                                                        ScopedTrace::construct_message(gtest_trace_3, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1291, Message::shl_3::<NumberOperationHint>(Message::shl_i8_array::<4>(Message::shl_i8_array::<5>({
                                                            Message::construct(t.p());
                                                            t.live()
                                                        }, rt::literal(b"hint\0")), rt::literal(b" = \0")), hint));
                                                    }
                                                    let _gtest_trace_3 = rt::guard(gtest_trace_3);
                                                    while !hint_done {
                                                        let index = GraphTest::parameter_type(
                                                            this as *mut GraphTest,
                                                            Type::any(),
                                                            0,
                                                        );
                                                        let length = GraphTest::parameter_type(
                                                            this as *mut GraphTest,
                                                            Type::unsigned31(),
                                                            1,
                                                        );
                                                        let mut effect =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        let control =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        effect = TFGraph::new_node_node_node_node_16(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::check_bounds(
                                                                RedundancyEliminationTest::simplified(
                                                                    this as *mut RedundancyEliminationTest,
                                                                ),
                                                                &raw const feedback1,
                                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                                            ),
                                                            index,
                                                            length,
                                                            effect,
                                                            control,
                                                        );
                                                        let check1 = effect;
                                                        let r1 = RedundancyEliminationTest::reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check1,
                                                        );
                                                        {
                                                            rt::scoped!(
                                                                AssertionResultExpectation,
                                                                gtest_are_ = AssertionResultExpectation {
                                                                    assertion_result: AssertionResult::from_bool(
                                                                        r1.changed()
                                                                    ),
                                                                    expected_result: true
                                                                }
                                                            );
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, basic_string<i8>);
                                                                    rt::temp!(t_3, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 1301, <basic_string<i8>>::to_string_view({
                                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                                c"r1.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r1.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1302, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::assign(t_2.live(), a);
                                                                }
                                                            }
                                                        }
                                                        effect = TFGraph::new_node_node_node_operator_3(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::speculative_to_number(
                                                                RedundancyEliminationTest::simplified(
                                                                    this as *mut RedundancyEliminationTest,
                                                                ),
                                                                hint,
                                                                &raw const feedback2,
                                                            ),
                                                            index,
                                                            effect,
                                                            control,
                                                        );
                                                        let to_number2 = effect;
                                                        let r2 = RedundancyEliminationTest::reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            to_number2,
                                                        );
                                                        {
                                                            rt::scoped!(
                                                                AssertionResultExpectation,
                                                                gtest_are_ = AssertionResultExpectation {
                                                                    assertion_result: AssertionResult::from_bool(
                                                                        r2.changed()
                                                                    ),
                                                                    expected_result: true
                                                                }
                                                            );
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, basic_string<i8>);
                                                                    rt::temp!(t_3, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 1308, <basic_string<i8>>::to_string_view({
                                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                                rt::temp!(t_2, Matcher<*mut Node>);
                                                                rt::temp!(
                                                                    t_3,
                                                                    PredicateFormatterFromMatcher<Matcher<*mut Node>>
                                                                );
                                                                make_predicate_formatter_from_matcher::<
                                                                    Matcher<*mut Node>,
                                                                >(
                                                                    t_3.p(),
                                                                    {
                                                                        is_speculative_to_number(t_2.p(), {
                                                                            <Matcher<*mut Node>>::construct_from_value(
                                                                                t.p(),
                                                                                check1,
                                                                            );
                                                                            t.live()
                                                                        });
                                                                        t_2.live()
                                                                    },
                                                                );
                                                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<*mut Node, *mut Node, 0, MatcherCastImplNodePtrMatcherNode>(&raw mut gtest_ar, t_3.live(), c"r2.replacement()".as_ptr(), &r2.replacement());
                                                            }
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1309, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::assign(t_2.live(), a);
                                                                }
                                                            }
                                                        }
                                                        hint_done = true;
                                                    }
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_TO_NUMBER_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_to_number_with_check_bounds_better_type_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_TO_NUMBER_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SpeculativeToNumberWithCheckBoundsBetterType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1287,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1287,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1287,
            ),
            UniquePtrRedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest,
                        >::new_redundancy_elimination_test_speculative_to_number_with_check_bounds_better_type_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_TO_NUMBER_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // speculative_to_number
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_TO_NUMBER_WITH_CHECK_BOUNDS_BETTER_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTestVtable {
        destroy: RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsBetterTypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest {
    pub base: RedundancyEliminationTest,
}

impl RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            typer = Typer::construct(
                GraphTest::broker(this as *mut GraphTest),
                <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::tick_counter(this as *mut GraphTest)
            )
        );
        let range = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(VectorFeedbackSource::begin_const(range).__i, VectorFeedbackSource::end_const(range).__i)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            1317,
                            Message::shl_3::<*const FeedbackSource>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<10>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"feedback1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            VectorFeedbackSource::begin_const(range_2).__i,
                            VectorFeedbackSource::end_const(range_2).__i,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            1318,
                                            Message::shl_3::<*const FeedbackSource>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<10>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"feedback2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !feedback2_done {
                                        for hint in rt::values_in(NUMBER_OPERATION_HINTS.p()) {
                                            let mut hint_done = false;
                                            while !hint_done {
                                                {
                                                    rt::local!(gtest_trace_3, ScopedTrace);
                                                    {
                                                        rt::temp!(t, Message);
                                                        ScopedTrace::construct_message(gtest_trace_3, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1319, Message::shl_3::<NumberOperationHint>(Message::shl_i8_array::<4>(Message::shl_i8_array::<5>({
                                                            Message::construct(t.p());
                                                            t.live()
                                                        }, rt::literal(b"hint\0")), rt::literal(b" = \0")), hint));
                                                    }
                                                    let _gtest_trace_3 = rt::guard(gtest_trace_3);
                                                    while !hint_done {
                                                        let index =
                                                            GraphTest::parameter_type(
                                                                this as *mut GraphTest,
                                                                Type::range_f64(
                                                                    42.0,
                                                                    42.0,
                                                                    WithZoneMixin::<
                                                                        WithInternalIsolateMixinTestWithContext,
                                                                    >::zone(
                                                                        this as *mut WithZoneMixin<
                                                                            WithInternalIsolateMixinTestWithContext,
                                                                        >,
                                                                    ),
                                                                ),
                                                                0,
                                                            );
                                                        let length = GraphTest::parameter_type(
                                                            this as *mut GraphTest,
                                                            Type::unsigned31(),
                                                            1,
                                                        );
                                                        let mut effect =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        let control =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        effect = TFGraph::new_node_node_node_node_16(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::check_bounds(
                                                                RedundancyEliminationTest::simplified(
                                                                    this as *mut RedundancyEliminationTest,
                                                                ),
                                                                &raw const feedback1,
                                                                FlagsBytecodeGraphBuilderFlag::new_3(),
                                                            ),
                                                            index,
                                                            length,
                                                            effect,
                                                            control,
                                                        );
                                                        let check1 = effect;
                                                        let r1 = RedundancyEliminationTest::reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check1,
                                                        );
                                                        {
                                                            rt::scoped!(
                                                                AssertionResultExpectation,
                                                                gtest_are_ = AssertionResultExpectation {
                                                                    assertion_result: AssertionResult::from_bool(
                                                                        r1.changed()
                                                                    ),
                                                                    expected_result: true
                                                                }
                                                            );
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, basic_string<i8>);
                                                                    rt::temp!(t_3, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 1329, <basic_string<i8>>::to_string_view({
                                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                                c"r1.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r1.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1330, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::assign(t_2.live(), a);
                                                                }
                                                            }
                                                        }
                                                        effect = TFGraph::new_node_node_node_operator_3(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::speculative_to_number(
                                                                RedundancyEliminationTest::simplified(
                                                                    this as *mut RedundancyEliminationTest,
                                                                ),
                                                                hint,
                                                                &raw const feedback2,
                                                            ),
                                                            index,
                                                            effect,
                                                            control,
                                                        );
                                                        let to_number2 = effect;
                                                        let r2 = RedundancyEliminationTest::reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            to_number2,
                                                        );
                                                        {
                                                            rt::scoped!(
                                                                AssertionResultExpectation,
                                                                gtest_are_ = AssertionResultExpectation {
                                                                    assertion_result: AssertionResult::from_bool(
                                                                        r2.changed()
                                                                    ),
                                                                    expected_result: true
                                                                }
                                                            );
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, basic_string<i8>);
                                                                    rt::temp!(t_3, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size: 64, _of: std::marker::PhantomData }, 1336, <basic_string<i8>>::to_string_view({
                                                                        get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                                                                rt::temp!(t_2, Matcher<*mut Node>);
                                                                rt::temp!(
                                                                    t_3,
                                                                    PredicateFormatterFromMatcher<Matcher<*mut Node>>
                                                                );
                                                                make_predicate_formatter_from_matcher::<
                                                                    Matcher<*mut Node>,
                                                                >(
                                                                    t_3.p(),
                                                                    {
                                                                        is_speculative_to_number(t_2.p(), {
                                                                            <Matcher<*mut Node>>::construct_from_value(
                                                                                t.p(),
                                                                                index,
                                                                            );
                                                                            t.live()
                                                                        });
                                                                        t_2.live()
                                                                    },
                                                                );
                                                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<*mut Node, *mut Node, 0, MatcherCastImplNodePtrMatcherNode>(&raw mut gtest_ar, t_3.live(), c"r2.replacement()".as_ptr(), &r2.replacement());
                                                            }
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t, Message);
                                                                    rt::temp!(t_2, AssertHelper);
                                                                    Message::construct(t.p());
                                                                    let a = t.live() as *const Message;
                                                                    AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1337, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::assign(t_2.live(), a);
                                                                }
                                                            }
                                                        }
                                                        hint_done = true;
                                                    }
                                                }
                                            }
                                        }
                                        feedback2_done = true;
                                    }
                                }
                            }
                        }
                        feedback1_done = true;
                    }
                }
            }
        }
    }
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_TO_NUMBER_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_redundancy_elimination_test_speculative_to_number_with_check_bounds_same_type_test_test_info() {
    *REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_TO_NUMBER_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SpeculativeToNumberWithCheckBoundsSameType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1315,
                );
                t_2.live()
            },
            get_type_id_redundancy_elimination_test(),
            SuiteApiResolver::<RedundancyEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1315,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1315,
            ),
            UniquePtrRedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest>>(TestFactoryImplVtable::<RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest>::new_redundancy_elimination_test_speculative_to_number_with_check_bounds_same_type_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RedundancyEliminationTest::construct(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_TO_NUMBER_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RedundancyEliminationTest::destroy(this as *mut RedundancyEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTestVtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest),
    pub set_up: unsafe fn(*mut RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest),
    pub tear_down: unsafe fn(*mut RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest),
    pub test_body: unsafe fn(*mut RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest),
    pub setup: unsafe fn(
        *mut RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUNDANCY_ELIMINATION_TEST_SPECULATIVE_TO_NUMBER_WITH_CHECK_BOUNDS_SAME_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTestVtable {
        destroy: RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest::destroy,
        delete: |p0| unsafe {
            RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RedundancyEliminationTestSpeculativeToNumberWithCheckBoundsSameTypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
