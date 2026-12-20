// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/redundancy-elimination-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1cfc_e1cfc, __Cr_unique_ptr_2dc0_a2dc0, __Cr_unique_ptr_3928_23928, __Cr_unique_ptr_5561_45561,
    __Cr_unique_ptr_c365_3c365, __Cr_unique_ptr_cf93_2cf93, make_unique_T_712, unique_ptr_0001, unique_ptr_11b1,
    unique_ptr_28a7, unique_ptr_2d04, unique_ptr_3e9f, unique_ptr_4693, unique_ptr_4a4c, unique_ptr_4bf3,
    unique_ptr_4f8d, unique_ptr_546e, unique_ptr_5752, unique_ptr_6b23, unique_ptr_6f72, unique_ptr_7218,
    unique_ptr_7c6c, unique_ptr_8a06, unique_ptr_8feb, unique_ptr_93b6, unique_ptr_93fa, unique_ptr_9573,
    unique_ptr_9793, unique_ptr_99f6, unique_ptr_9b84, unique_ptr_9bef, unique_ptr_9fc5, unique_ptr_a3c6,
    unique_ptr_aefc, unique_ptr_b6c3, unique_ptr_b8e0, unique_ptr_c488, unique_ptr_dd3a, unique_ptr_df1e,
    unique_ptr_e0a8, unique_ptr_e5d0, unique_ptr_e675, unique_ptr_f040, unique_ptr_f5d3, unique_ptr_f72f,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_FeedbackSource;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::flags::Flags;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, check_for_minus_zero_mode};
use crate::src::compiler::graph_reducer::{AdvancedReducer_Editor, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_operator::{MachineOperatorBuilder, MachineOperatorBuilder_AlignmentRequirements};
use crate::src::compiler::node::Node;
use crate::src::compiler::redundancy_elimination::RedundancyElimination;
use crate::src::compiler::simplified_operator::{
    CheckTaggedInputMode, NumberOperationHint, SimplifiedOperatorBuilder, check_tagged_input_mode,
    number_operation_hint,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_typer::Typer;
use crate::src::compiler::turbofan_types::Type;
use crate::src::objects::feedback_vector::{FeedbackVector, FeedbackVectorSpec};
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::{
    IsSpeculativeNumberAdd, IsSpeculativeNumberEqual, IsSpeculativeNumberLessThan, IsSpeculativeNumberLessThanOrEqual,
    IsSpeculativeNumberSubtract, IsSpeculativeSmallIntegerAdd, IsSpeculativeSmallIntegerSubtract,
    IsSpeculativeToNumber,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::MakePredicateFormatterFromMatcher_Matcher_Node_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_NumberOperationHint;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_RedundancyEliminationTest;
use crate::test_::unittests::test_utils::{TestWithNativeContext, WithDefaultPlatformMixin, WithZoneMixin};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher_Matcher_Node_ptr, unused__,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_nice_strict::NiceMock_MockAdvancedReducerEditor;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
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
pub struct RedundancyEliminationTest {
    pub base: GraphTest,
    pub editor_: NiceMock_MockAdvancedReducerEditor,
    pub vector_slot_pairs_: vector_FeedbackSource,
    pub feedback2_: FeedbackSource,
    pub javascript_: JSOperatorBuilder,
    pub simplified_: SimplifiedOperatorBuilder,
    pub machine_: MachineOperatorBuilder,
    pub jsgraph_: JSGraph,
    pub reducer_: RedundancyElimination,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest),
    pub delete: unsafe fn(*mut RedundancyEliminationTest),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest),
    pub Setup: unsafe fn(*mut RedundancyEliminationTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_VTABLE: rt::Const<(rt::VTable<RedundancyEliminationTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RedundancyEliminationTest_vtable {
            destroy: RedundancyEliminationTest::dtor,
            delete: |p0| unsafe {
                RedundancyEliminationTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RedundancyEliminationTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, num_parameters: i32) {
        GraphTest::ctor(this as *mut GraphTest, num_parameters);
        *(this as *mut *const rt::Table) = &raw const RedundancyEliminationTest_VTABLE.0.0.slots as *const rt::Table;
        NiceMock_MockAdvancedReducerEditor::ctor(&raw mut (*this).editor_);
        (*this).vector_slot_pairs_ = vector_FeedbackSource::new();
        (*this).feedback2_ = FeedbackSource::new();
        JSOperatorBuilder::ctor(
            &raw mut (*this).javascript_,
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
        );
        SimplifiedOperatorBuilder::ctor(
            &raw mut (*this).simplified_,
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
        );
        MachineOperatorBuilder::ctor(
            &raw mut (*this).machine_,
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        JSGraph::ctor(
            &raw mut (*this).jsgraph_,
            TestWithNativeContext::isolate::<WithDefaultPlatformMixin<Test>, 0>(this as *const TestWithNativeContext),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            &raw mut (*this).javascript_,
            &raw mut (*this).simplified_,
            &raw mut (*this).machine_,
        );
        RedundancyElimination::ctor(
            &raw mut (*this).reducer_,
            &raw mut (*this).editor_ as *mut AdvancedReducer_Editor,
            &raw mut (*this).jsgraph_,
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
        );
        // Initialize the {reducer_} state for the Start node.
        RedundancyElimination::Reduce(
            &raw mut (*this).reducer_,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        // Create a feedback vector with two CALL_IC slots.
        rt::local!(spec_, FeedbackVectorSpec);
        FeedbackVectorSpec::ctor(
            spec_,
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
        );
        let slot1 = FeedbackVectorSpec::AddCallICSlot(spec_);
        let slot2 = FeedbackVectorSpec::AddCallICSlot(spec_);
        let feedback_vector = FeedbackVector::NewForTesting(
            TestWithNativeContext::isolate::<WithDefaultPlatformMixin<Test>, 0>(this as *const TestWithNativeContext),
            spec_,
        );
        vector_FeedbackSource::__Cr_push_back_T_780bf(&raw mut (*this).vector_slot_pairs_, FeedbackSource::new());
        {
            rt::local!(t_1, FeedbackSource);
            FeedbackSource::ctor_Handle_FeedbackVector(t_1, feedback_vector, slot1);
            vector_FeedbackSource::__Cr_push_back_T_780bf(&raw mut (*this).vector_slot_pairs_, *t_1);
        }
        {
            rt::local!(t_2, FeedbackSource);
            FeedbackSource::ctor_Handle_FeedbackVector(t_2, feedback_vector, slot2);
            vector_FeedbackSource::__Cr_push_back_T_780bf(&raw mut (*this).vector_slot_pairs_, *t_2);
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const RedundancyEliminationTest_VTABLE.0.0.slots as *const rt::Table;
        RedundancyElimination::dtor(&raw mut (*this).reducer_);
        JSGraph::dtor(&raw mut (*this).jsgraph_);
        vector_FeedbackSource::__Cr_dtor_6810b(&raw mut (*this).vector_slot_pairs_);
        NiceMock_MockAdvancedReducerEditor::dtor(&raw mut (*this).editor_);
        GraphTest::dtor(this as *mut GraphTest);
    }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        RedundancyElimination::Reduce(&raw mut (*this).reducer_, node)
    }

    #[inline]
    pub unsafe fn vector_slot_pairs(this: *const Self) -> *const vector_FeedbackSource {
        &raw const (*this).vector_slot_pairs_
    }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder { &raw mut (*this).simplified_ }
}

pub static kCheckForMinusZeroModes: rt::Const<[CheckForMinusZeroMode; 2]> =
    rt::Const::new([check_for_minus_zero_mode::kCheckForMinusZero, check_for_minus_zero_mode::kDontCheckForMinusZero]);

pub static kCheckTaggedInputModes: rt::Const<[CheckTaggedInputMode; 2]> =
    rt::Const::new([check_tagged_input_mode::kNumber, check_tagged_input_mode::kNumberOrOddball]);

pub static kNumberOperationHints: rt::Const<[NumberOperationHint; 4]> = rt::Const::new([
    number_operation_hint::kSignedSmall,
    number_operation_hint::kSignedSmallInputs,
    number_operation_hint::kNumber,
    number_operation_hint::kNumberOrOddball,
]);

// -----------------------------------------------------------------------------
// CheckBounds

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckBounds_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckBounds_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_CheckBounds_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckBounds_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckBounds_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_CheckBounds_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_CheckBounds_Test),
    pub Setup: unsafe fn(*mut RedundancyEliminationTest_CheckBounds_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckBounds_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_CheckBounds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckBounds_Test_vtable {
        destroy: RedundancyEliminationTest_CheckBounds_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckBounds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckBounds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckBounds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckBounds_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckBounds
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_89, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_89,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            89,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_89 = rt::guard(gtest_trace_89);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_90, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_90,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            90,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_90 = rt::guard(gtest_trace_90);
                                    while !feedback2_done {
                                        let index = GraphTest::Parameter(this as *mut GraphTest, 0);
                                        let length = GraphTest::Parameter(this as *mut GraphTest, 1);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckBounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                                Flags::<u8, u8>::base_new_c7c33(),
                                            ),
                                            index,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 99, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 100, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckBounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                                Flags::<u8, u8>::base_new_c7c33(),
                                            ),
                                            index,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 105, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_14, Message);
                                                    rt::temp!(t_16, AssertHelper);
                                                    Message::ctor(t_14.p());
                                                    let a_15 = t_14.live() as *const Message;
                                                    AssertHelper::ctor(t_16.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 106, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_16.live(), a_15);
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

pub static RedundancyEliminationTest_CheckBounds_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckBounds_Test_test_info_() {
    *RedundancyEliminationTest_CheckBounds_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1cfc_e1cfc);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                88,
            ),
            __Cr_unique_ptr_1cfc_e1cfc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RedundancyEliminationTest_CheckBounds_Test>>(
                    TestFactoryImpl::<RedundancyEliminationTest_CheckBounds_Test>::internal_new_e31b6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckBounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// CheckNumber

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckNumberSubsumedByCheckSmi_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckNumberSubsumedByCheckSmi_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_CheckNumberSubsumedByCheckSmi_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckNumberSubsumedByCheckSmi_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckNumberSubsumedByCheckSmi_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_CheckNumberSubsumedByCheckSmi_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_CheckNumberSubsumedByCheckSmi_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_CheckNumberSubsumedByCheckSmi_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckNumberSubsumedByCheckSmi_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_CheckNumberSubsumedByCheckSmi_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckNumberSubsumedByCheckSmi_Test_vtable {
        destroy: RedundancyEliminationTest_CheckNumberSubsumedByCheckSmi_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckNumberSubsumedByCheckSmi_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckNumberSubsumedByCheckSmi_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckNumberSubsumedByCheckSmi_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckNumberSubsumedByCheckSmi_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckNumber
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_115, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_115,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            115,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_115 = rt::guard(gtest_trace_115);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_116, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_116,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            116,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_116 = rt::guard(gtest_trace_116);
                                    while !feedback2_done {
                                        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckSmi(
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
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 124, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 125, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckNumber(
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
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 130, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_14, Message);
                                                    rt::temp!(t_16, AssertHelper);
                                                    Message::ctor(t_14.p());
                                                    let a_15 = t_14.live() as *const Message;
                                                    AssertHelper::ctor(t_16.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 131, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_16.live(), a_15);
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

pub static RedundancyEliminationTest_CheckNumberSubsumedByCheckSmi_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckNumberSubsumedByCheckSmi_Test_test_info_() {
    *RedundancyEliminationTest_CheckNumberSubsumedByCheckSmi_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_93b6);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckNumberSubsumedByCheckSmi".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                114,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                114,
            ),
            unique_ptr_93b6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RedundancyEliminationTest_CheckNumberSubsumedByCheckSmi_Test>,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_CheckNumberSubsumedByCheckSmi_Test,
                >::internal_new_7fe12());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckNumberSubsumedByCheckSmi_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// CheckReceiver

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckReceiver_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckReceiver_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_CheckReceiver_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckReceiver_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckReceiver_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_CheckReceiver_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_CheckReceiver_Test),
    pub Setup: unsafe fn(*mut RedundancyEliminationTest_CheckReceiver_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckReceiver_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_CheckReceiver_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckReceiver_Test_vtable {
        destroy: RedundancyEliminationTest_CheckReceiver_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckReceiver_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckReceiver_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckReceiver_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckReceiver_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckReceiver
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::CheckReceiver(RedundancyEliminationTest::simplified(
                this as *mut RedundancyEliminationTest,
            )),
            value,
            effect,
            control,
        );
        let check1 = effect;
        let r1 = RedundancyEliminationTest::Reduce(this as *mut RedundancyEliminationTest, check1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        147,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r1.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"r1.replacement()".as_ptr(),
                c"check1".as_ptr(),
                &r1.replacement(),
                &raw const check1,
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
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                        148,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::CheckReceiver(RedundancyEliminationTest::simplified(
                this as *mut RedundancyEliminationTest,
            )),
            value,
            effect,
            control,
        );
        let check2 = effect;
        let r2 = RedundancyEliminationTest::Reduce(this as *mut RedundancyEliminationTest, check2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        153,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r2.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"r2.replacement()".as_ptr(),
                c"check1".as_ptr(),
                &r2.replacement(),
                &raw const check1,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub static RedundancyEliminationTest_CheckReceiver_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckReceiver_Test_test_info_() {
    *RedundancyEliminationTest_CheckReceiver_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9b84);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckReceiver".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                139,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                139,
            ),
            unique_ptr_9b84::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RedundancyEliminationTest_CheckReceiver_Test>>(
                    TestFactoryImpl::<RedundancyEliminationTest_CheckReceiver_Test>::internal_new_2440a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckReceiver_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// CheckReceiverOrNullOrUndefined

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckReceiverOrNullOrUndefined_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckReceiverOrNullOrUndefined_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_CheckReceiverOrNullOrUndefined_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckReceiverOrNullOrUndefined_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckReceiverOrNullOrUndefined_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_CheckReceiverOrNullOrUndefined_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_CheckReceiverOrNullOrUndefined_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_CheckReceiverOrNullOrUndefined_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckReceiverOrNullOrUndefined_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_CheckReceiverOrNullOrUndefined_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckReceiverOrNullOrUndefined_Test_vtable {
        destroy: RedundancyEliminationTest_CheckReceiverOrNullOrUndefined_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckReceiverOrNullOrUndefined_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckReceiverOrNullOrUndefined_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckReceiverOrNullOrUndefined_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckReceiverOrNullOrUndefined_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckReceiverOrNullOrUndefined
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::CheckReceiverOrNullOrUndefined(RedundancyEliminationTest::simplified(
                this as *mut RedundancyEliminationTest,
            )),
            value,
            effect,
            control,
        );
        let check1 = effect;
        let r1 = RedundancyEliminationTest::Reduce(this as *mut RedundancyEliminationTest, check1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        168,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r1.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"r1.replacement()".as_ptr(),
                c"check1".as_ptr(),
                &r1.replacement(),
                &raw const check1,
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
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                        169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::CheckReceiverOrNullOrUndefined(RedundancyEliminationTest::simplified(
                this as *mut RedundancyEliminationTest,
            )),
            value,
            effect,
            control,
        );
        let check2 = effect;
        let r2 = RedundancyEliminationTest::Reduce(this as *mut RedundancyEliminationTest, check2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        174,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r2.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"r2.replacement()".as_ptr(),
                c"check1".as_ptr(),
                &r2.replacement(),
                &raw const check1,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                        175,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub static RedundancyEliminationTest_CheckReceiverOrNullOrUndefined_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckReceiverOrNullOrUndefined_Test_test_info_() {
    *RedundancyEliminationTest_CheckReceiverOrNullOrUndefined_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5561_45561);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckReceiverOrNullOrUndefined".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                160,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                160,
            ),
            __Cr_unique_ptr_5561_45561::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RedundancyEliminationTest_CheckReceiverOrNullOrUndefined_Test>,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_CheckReceiverOrNullOrUndefined_Test,
                >::internal_new_aaf91());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckReceiverOrNullOrUndefined_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckReceiverOrNullOrUndefinedSubsumedByCheckReceiver_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckReceiverOrNullOrUndefinedSubsumedByCheckReceiver_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_CheckReceiverOrNullOrUndefinedSubsumedByCheckReceiver_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckReceiverOrNullOrUndefinedSubsumedByCheckReceiver_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckReceiverOrNullOrUndefinedSubsumedByCheckReceiver_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_CheckReceiverOrNullOrUndefinedSubsumedByCheckReceiver_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_CheckReceiverOrNullOrUndefinedSubsumedByCheckReceiver_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_CheckReceiverOrNullOrUndefinedSubsumedByCheckReceiver_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckReceiverOrNullOrUndefinedSubsumedByCheckReceiver_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_CheckReceiverOrNullOrUndefinedSubsumedByCheckReceiver_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckReceiverOrNullOrUndefinedSubsumedByCheckReceiver_Test_vtable {
        destroy: RedundancyEliminationTest_CheckReceiverOrNullOrUndefinedSubsumedByCheckReceiver_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckReceiverOrNullOrUndefinedSubsumedByCheckReceiver_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckReceiverOrNullOrUndefinedSubsumedByCheckReceiver_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckReceiverOrNullOrUndefinedSubsumedByCheckReceiver_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckReceiverOrNullOrUndefinedSubsumedByCheckReceiver_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::CheckReceiver(RedundancyEliminationTest::simplified(
                this as *mut RedundancyEliminationTest,
            )),
            value,
            effect,
            control,
        );
        let check1 = effect;
        let r1 = RedundancyEliminationTest::Reduce(this as *mut RedundancyEliminationTest, check1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        187,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r1.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"r1.replacement()".as_ptr(),
                c"check1".as_ptr(),
                &r1.replacement(),
                &raw const check1,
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
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                        188,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::CheckReceiverOrNullOrUndefined(RedundancyEliminationTest::simplified(
                this as *mut RedundancyEliminationTest,
            )),
            value,
            effect,
            control,
        );
        let check2 = effect;
        let r2 = RedundancyEliminationTest::Reduce(this as *mut RedundancyEliminationTest, check2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        193,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r2.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"r2.replacement()".as_ptr(),
                c"check1".as_ptr(),
                &r2.replacement(),
                &raw const check1,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub static RedundancyEliminationTest_CheckReceiverOrNullOrUndefinedSubsumedByCheckReceiver_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckReceiverOrNullOrUndefinedSubsumedByCheckReceiver_Test_test_info_() {
    *RedundancyEliminationTest_CheckReceiverOrNullOrUndefinedSubsumedByCheckReceiver_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_546e);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckReceiverOrNullOrUndefinedSubsumedByCheckReceiver".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                179,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                179,
            ),
            unique_ptr_546e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        RedundancyEliminationTest_CheckReceiverOrNullOrUndefinedSubsumedByCheckReceiver_Test,
                    >,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_CheckReceiverOrNullOrUndefinedSubsumedByCheckReceiver_Test,
                >::internal_new_4ad88());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckReceiverOrNullOrUndefinedSubsumedByCheckReceiver_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// CheckString

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckStringSubsumedByCheckInternalizedString_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckStringSubsumedByCheckInternalizedString_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_CheckStringSubsumedByCheckInternalizedString_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckStringSubsumedByCheckInternalizedString_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckStringSubsumedByCheckInternalizedString_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_CheckStringSubsumedByCheckInternalizedString_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_CheckStringSubsumedByCheckInternalizedString_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_CheckStringSubsumedByCheckInternalizedString_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckStringSubsumedByCheckInternalizedString_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_CheckStringSubsumedByCheckInternalizedString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckStringSubsumedByCheckInternalizedString_Test_vtable {
        destroy: RedundancyEliminationTest_CheckStringSubsumedByCheckInternalizedString_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckStringSubsumedByCheckInternalizedString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckStringSubsumedByCheckInternalizedString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckStringSubsumedByCheckInternalizedString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckStringSubsumedByCheckInternalizedString_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckString
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback_done = false;
            while !feedback_done {
                {
                    rt::local!(gtest_trace_202, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_202,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            202,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<9>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback".as_ptr() as *const [i8; 9],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback,
                            ),
                        );
                    }
                    let _gtest_trace_202 = rt::guard(gtest_trace_202);
                    while !feedback_done {
                        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            GraphTest::graph(this as *mut GraphTest),
                            SimplifiedOperatorBuilder::CheckInternalizedString(RedundancyEliminationTest::simplified(
                                this as *mut RedundancyEliminationTest,
                            )),
                            value,
                            effect,
                            control,
                        );
                        let check1 = effect;
                        let r1 = RedundancyEliminationTest::Reduce(this as *mut RedundancyEliminationTest, check1);
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                expected_result: true,
                            };
                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_5, string);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::ctor(t_2.p());
                                    let a_3 = t_2.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_4.p(),
                                        TestPartResult::kFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_:
                                                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                    .as_ptr(),
                                            __size_: 64,
                                            _of: std::marker::PhantomData,
                                        },
                                        210,
                                        string::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_5.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"r1.Changed()".as_ptr(),
                                                c"false".as_ptr(),
                                                c"true".as_ptr(),
                                            );
                                            t_5.live()
                                        }),
                                    );
                                    AssertHelper::op_assign(t_4.live(), a_3);
                                }
                                return;
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                &raw mut gtest_ar,
                                c"r1.replacement()".as_ptr(),
                                c"check1".as_ptr(),
                                &r1.replacement(),
                                &raw const check1,
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_6, Message);
                                    rt::temp!(t_8, AssertHelper);
                                    Message::ctor(t_6.p());
                                    let a_7 = t_6.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_8.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                                        211,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_8.live(), a_7);
                                }
                            }
                        }
                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            GraphTest::graph(this as *mut GraphTest),
                            SimplifiedOperatorBuilder::CheckString(
                                RedundancyEliminationTest::simplified(this as *mut RedundancyEliminationTest),
                                &raw const feedback,
                            ),
                            value,
                            effect,
                            control,
                        );
                        let check2 = effect;
                        let r2 = RedundancyEliminationTest::Reduce(this as *mut RedundancyEliminationTest, check2);
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                expected_result: true,
                            };
                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_9, Message);
                                    rt::temp!(t_12, string);
                                    rt::temp!(t_11, AssertHelper);
                                    Message::ctor(t_9.p());
                                    let a_10 = t_9.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_11.p(),
                                        TestPartResult::kFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_:
                                                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                    .as_ptr(),
                                            __size_: 64,
                                            _of: std::marker::PhantomData,
                                        },
                                        216,
                                        string::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_12.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"r2.Changed()".as_ptr(),
                                                c"false".as_ptr(),
                                                c"true".as_ptr(),
                                            );
                                            t_12.live()
                                        }),
                                    );
                                    AssertHelper::op_assign(t_11.live(), a_10);
                                }
                                return;
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                &raw mut gtest_ar,
                                c"r2.replacement()".as_ptr(),
                                c"check1".as_ptr(),
                                &r2.replacement(),
                                &raw const check1,
                            );
                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_13, Message);
                                    rt::temp!(t_15, AssertHelper);
                                    Message::ctor(t_13.p());
                                    let a_14 = t_13.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_15.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                                        217,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_15.live(), a_14);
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

pub static RedundancyEliminationTest_CheckStringSubsumedByCheckInternalizedString_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckStringSubsumedByCheckInternalizedString_Test_test_info_() {
    *RedundancyEliminationTest_CheckStringSubsumedByCheckInternalizedString_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5752);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckStringSubsumedByCheckInternalizedString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                201,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                201,
            ),
            unique_ptr_5752::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RedundancyEliminationTest_CheckStringSubsumedByCheckInternalizedString_Test>,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_CheckStringSubsumedByCheckInternalizedString_Test,
                >::internal_new_c63bf());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckStringSubsumedByCheckInternalizedString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// CheckSymbol

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckSymbol_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckSymbol_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_CheckSymbol_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckSymbol_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckSymbol_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_CheckSymbol_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_CheckSymbol_Test),
    pub Setup: unsafe fn(*mut RedundancyEliminationTest_CheckSymbol_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckSymbol_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_CheckSymbol_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckSymbol_Test_vtable {
        destroy: RedundancyEliminationTest_CheckSymbol_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckSymbol_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckSymbol_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckSymbol_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckSymbol_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckSymbol
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::CheckSymbol(RedundancyEliminationTest::simplified(
                this as *mut RedundancyEliminationTest,
            )),
            value,
            effect,
            control,
        );
        let check1 = effect;
        let r1 = RedundancyEliminationTest::Reduce(this as *mut RedundancyEliminationTest, check1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        232,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r1.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"r1.replacement()".as_ptr(),
                c"check1".as_ptr(),
                &r1.replacement(),
                &raw const check1,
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
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                        233,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            SimplifiedOperatorBuilder::CheckSymbol(RedundancyEliminationTest::simplified(
                this as *mut RedundancyEliminationTest,
            )),
            value,
            effect,
            control,
        );
        let check2 = effect;
        let r2 = RedundancyEliminationTest::Reduce(this as *mut RedundancyEliminationTest, check2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            __size_: 64,
                            _of: std::marker::PhantomData,
                        },
                        238,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r2.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"r2.replacement()".as_ptr(),
                c"check1".as_ptr(),
                &r2.replacement(),
                &raw const check1,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub static RedundancyEliminationTest_CheckSymbol_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckSymbol_Test_test_info_() {
    *RedundancyEliminationTest_CheckSymbol_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4693);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckSymbol".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                224,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                224,
            ),
            unique_ptr_4693::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RedundancyEliminationTest_CheckSymbol_Test>>(
                    TestFactoryImpl::<RedundancyEliminationTest_CheckSymbol_Test>::internal_new_89a57(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckSymbol_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// CheckedFloat64ToInt32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedFloat64ToInt32_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedFloat64ToInt32_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_CheckedFloat64ToInt32_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckedFloat64ToInt32_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckedFloat64ToInt32_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_CheckedFloat64ToInt32_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_CheckedFloat64ToInt32_Test),
    pub Setup:
        unsafe fn(*mut RedundancyEliminationTest_CheckedFloat64ToInt32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckedFloat64ToInt32_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_CheckedFloat64ToInt32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckedFloat64ToInt32_Test_vtable {
        destroy: RedundancyEliminationTest_CheckedFloat64ToInt32_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckedFloat64ToInt32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckedFloat64ToInt32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckedFloat64ToInt32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckedFloat64ToInt32_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckedFloat64ToInt32
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_246, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_246,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            246,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_246 = rt::guard(gtest_trace_246);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_247, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_247,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            247,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_247 = rt::guard(gtest_trace_247);
                                    while !feedback2_done {
                                        for mode in rt::values_in(kCheckForMinusZeroModes.p()) {
                                            let mut mode_done = false;
                                            while !mode_done {
                                                {
                                                    rt::local!(gtest_trace_248, ScopedTrace);
                                                    {
                                                        rt::temp!(t_3, Message);
                                                        ScopedTrace::ctor_Message(gtest_trace_248, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 248, Message::op_shl_CheckForMinusZeroMode(Message::op_shl_i8_array_ref::<4>(Message::op_shl_i8_array_ref::<5>({
                                                            Message::ctor(t_3.p());
                                                            t_3.live()
                                                        }, c"mode".as_ptr() as *const [i8; 5]), c" = ".as_ptr() as *const [i8; 4]), mode));
                                                    }
                                                    let _gtest_trace_248 = rt::guard(gtest_trace_248);
                                                    while !mode_done {
                                                        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
                                                        let mut effect =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        let control =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::CheckedFloat64ToInt32(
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
                                                        let r1 = RedundancyEliminationTest::Reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check1,
                                                        );
                                                        {
                                                            let mut gtest_are_ = AssertionResultExpectation {
                                                                assertion_result: AssertionResult::new_bool_0(
                                                                    r1.Changed(),
                                                                ),
                                                                expected_result: true,
                                                            };
                                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t_4, Message);
                                                                    rt::temp!(t_7, string);
                                                                    rt::temp!(t_6, AssertHelper);
                                                                    Message::ctor(t_4.p());
                                                                    let a_5 = t_4.live() as *const Message;
                                                                    AssertHelper::ctor_string_view(t_6.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 257, string::to_string_view({
                                                                        GetBoolAssertionFailureMessage(t_7.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                                        t_7.live()
                                                                    }));
                                                                    AssertHelper::op_assign(t_6.live(), a_5);
                                                                }
                                                                return;
                                                            }
                                                        }
                                                        {
                                                            let mut gtest_ar = rt::room!(AssertionResult);
                                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<
                                                                Node,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                c"r1.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r1.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t_8, Message);
                                                                    rt::temp!(t_10, AssertHelper);
                                                                    Message::ctor(t_8.p());
                                                                    let a_9 = t_8.live() as *const Message;
                                                                    AssertHelper::ctor(t_10.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 258, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::op_assign(t_10.live(), a_9);
                                                                }
                                                            }
                                                        }
                                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::CheckedFloat64ToInt32(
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
                                                        let r2 = RedundancyEliminationTest::Reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check2,
                                                        );
                                                        {
                                                            let mut gtest_are_ = AssertionResultExpectation {
                                                                assertion_result: AssertionResult::new_bool_0(
                                                                    r2.Changed(),
                                                                ),
                                                                expected_result: true,
                                                            };
                                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t_11, Message);
                                                                    rt::temp!(t_14, string);
                                                                    rt::temp!(t_13, AssertHelper);
                                                                    Message::ctor(t_11.p());
                                                                    let a_12 = t_11.live() as *const Message;
                                                                    AssertHelper::ctor_string_view(t_13.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 264, string::to_string_view({
                                                                        GetBoolAssertionFailureMessage(t_14.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                                        t_14.live()
                                                                    }));
                                                                    AssertHelper::op_assign(t_13.live(), a_12);
                                                                }
                                                                return;
                                                            }
                                                        }
                                                        {
                                                            let mut gtest_ar = rt::room!(AssertionResult);
                                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<
                                                                Node,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                c"r2.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r2.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t_15, Message);
                                                                    rt::temp!(t_17, AssertHelper);
                                                                    Message::ctor(t_15.p());
                                                                    let a_16 = t_15.live() as *const Message;
                                                                    AssertHelper::ctor(t_17.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 265, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::op_assign(t_17.live(), a_16);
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

pub static RedundancyEliminationTest_CheckedFloat64ToInt32_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckedFloat64ToInt32_Test_test_info_() {
    *RedundancyEliminationTest_CheckedFloat64ToInt32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6f72);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckedFloat64ToInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                245,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                245,
            ),
            unique_ptr_6f72::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RedundancyEliminationTest_CheckedFloat64ToInt32_Test>>(
                    TestFactoryImpl::<RedundancyEliminationTest_CheckedFloat64ToInt32_Test>::internal_new_2635a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckedFloat64ToInt32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// CheckedFloat64ToInt64

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedFloat64ToInt64_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedFloat64ToInt64_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_CheckedFloat64ToInt64_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckedFloat64ToInt64_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckedFloat64ToInt64_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_CheckedFloat64ToInt64_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_CheckedFloat64ToInt64_Test),
    pub Setup:
        unsafe fn(*mut RedundancyEliminationTest_CheckedFloat64ToInt64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckedFloat64ToInt64_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_CheckedFloat64ToInt64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckedFloat64ToInt64_Test_vtable {
        destroy: RedundancyEliminationTest_CheckedFloat64ToInt64_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckedFloat64ToInt64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckedFloat64ToInt64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckedFloat64ToInt64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckedFloat64ToInt64_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckedFloat64ToInt64
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_275, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_275,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            275,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_275 = rt::guard(gtest_trace_275);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_276, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_276,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            276,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_276 = rt::guard(gtest_trace_276);
                                    while !feedback2_done {
                                        for mode in rt::values_in(kCheckForMinusZeroModes.p()) {
                                            let mut mode_done = false;
                                            while !mode_done {
                                                {
                                                    rt::local!(gtest_trace_277, ScopedTrace);
                                                    {
                                                        rt::temp!(t_3, Message);
                                                        ScopedTrace::ctor_Message(gtest_trace_277, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 277, Message::op_shl_CheckForMinusZeroMode(Message::op_shl_i8_array_ref::<4>(Message::op_shl_i8_array_ref::<5>({
                                                            Message::ctor(t_3.p());
                                                            t_3.live()
                                                        }, c"mode".as_ptr() as *const [i8; 5]), c" = ".as_ptr() as *const [i8; 4]), mode));
                                                    }
                                                    let _gtest_trace_277 = rt::guard(gtest_trace_277);
                                                    while !mode_done {
                                                        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
                                                        let mut effect =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        let control =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::CheckedFloat64ToInt64(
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
                                                        let r1 = RedundancyEliminationTest::Reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check1,
                                                        );
                                                        {
                                                            let mut gtest_are_ = AssertionResultExpectation {
                                                                assertion_result: AssertionResult::new_bool_0(
                                                                    r1.Changed(),
                                                                ),
                                                                expected_result: true,
                                                            };
                                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t_4, Message);
                                                                    rt::temp!(t_7, string);
                                                                    rt::temp!(t_6, AssertHelper);
                                                                    Message::ctor(t_4.p());
                                                                    let a_5 = t_4.live() as *const Message;
                                                                    AssertHelper::ctor_string_view(t_6.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 286, string::to_string_view({
                                                                        GetBoolAssertionFailureMessage(t_7.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                                        t_7.live()
                                                                    }));
                                                                    AssertHelper::op_assign(t_6.live(), a_5);
                                                                }
                                                                return;
                                                            }
                                                        }
                                                        {
                                                            let mut gtest_ar = rt::room!(AssertionResult);
                                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<
                                                                Node,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                c"r1.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r1.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t_8, Message);
                                                                    rt::temp!(t_10, AssertHelper);
                                                                    Message::ctor(t_8.p());
                                                                    let a_9 = t_8.live() as *const Message;
                                                                    AssertHelper::ctor(t_10.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 287, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::op_assign(t_10.live(), a_9);
                                                                }
                                                            }
                                                        }
                                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::CheckedFloat64ToInt64(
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
                                                        let r2 = RedundancyEliminationTest::Reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check2,
                                                        );
                                                        {
                                                            let mut gtest_are_ = AssertionResultExpectation {
                                                                assertion_result: AssertionResult::new_bool_0(
                                                                    r2.Changed(),
                                                                ),
                                                                expected_result: true,
                                                            };
                                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t_11, Message);
                                                                    rt::temp!(t_14, string);
                                                                    rt::temp!(t_13, AssertHelper);
                                                                    Message::ctor(t_11.p());
                                                                    let a_12 = t_11.live() as *const Message;
                                                                    AssertHelper::ctor_string_view(t_13.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 293, string::to_string_view({
                                                                        GetBoolAssertionFailureMessage(t_14.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                                        t_14.live()
                                                                    }));
                                                                    AssertHelper::op_assign(t_13.live(), a_12);
                                                                }
                                                                return;
                                                            }
                                                        }
                                                        {
                                                            let mut gtest_ar = rt::room!(AssertionResult);
                                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<
                                                                Node,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                c"r2.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r2.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t_15, Message);
                                                                    rt::temp!(t_17, AssertHelper);
                                                                    Message::ctor(t_15.p());
                                                                    let a_16 = t_15.live() as *const Message;
                                                                    AssertHelper::ctor(t_17.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 294, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::op_assign(t_17.live(), a_16);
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

pub static RedundancyEliminationTest_CheckedFloat64ToInt64_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckedFloat64ToInt64_Test_test_info_() {
    *RedundancyEliminationTest_CheckedFloat64ToInt64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3928_23928);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckedFloat64ToInt64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                274,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                274,
            ),
            __Cr_unique_ptr_3928_23928::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RedundancyEliminationTest_CheckedFloat64ToInt64_Test>>(
                    TestFactoryImpl::<RedundancyEliminationTest_CheckedFloat64ToInt64_Test>::internal_new_83e62(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckedFloat64ToInt64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// CheckedInt32ToTaggedSigned

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedInt32ToTaggedSigned_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedInt32ToTaggedSigned_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_CheckedInt32ToTaggedSigned_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckedInt32ToTaggedSigned_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckedInt32ToTaggedSigned_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_CheckedInt32ToTaggedSigned_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_CheckedInt32ToTaggedSigned_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_CheckedInt32ToTaggedSigned_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckedInt32ToTaggedSigned_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_CheckedInt32ToTaggedSigned_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckedInt32ToTaggedSigned_Test_vtable {
        destroy: RedundancyEliminationTest_CheckedInt32ToTaggedSigned_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckedInt32ToTaggedSigned_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckedInt32ToTaggedSigned_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckedInt32ToTaggedSigned_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckedInt32ToTaggedSigned_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckedInt32ToTaggedSigned
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_304, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_304,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            304,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_304 = rt::guard(gtest_trace_304);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_305, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_305,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            305,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_305 = rt::guard(gtest_trace_305);
                                    while !feedback2_done {
                                        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedInt32ToTaggedSigned(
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
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 314, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 315, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedInt32ToTaggedSigned(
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
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 321, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_14, Message);
                                                    rt::temp!(t_16, AssertHelper);
                                                    Message::ctor(t_14.p());
                                                    let a_15 = t_14.live() as *const Message;
                                                    AssertHelper::ctor(t_16.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 322, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_16.live(), a_15);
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

pub static RedundancyEliminationTest_CheckedInt32ToTaggedSigned_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckedInt32ToTaggedSigned_Test_test_info_() {
    *RedundancyEliminationTest_CheckedInt32ToTaggedSigned_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4bf3);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckedInt32ToTaggedSigned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                303,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                303,
            ),
            unique_ptr_4bf3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RedundancyEliminationTest_CheckedInt32ToTaggedSigned_Test>,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_CheckedInt32ToTaggedSigned_Test,
                >::internal_new_3a41d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckedInt32ToTaggedSigned_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// CheckedInt64ToInt32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedInt64ToInt32_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedInt64ToInt32_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_CheckedInt64ToInt32_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckedInt64ToInt32_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckedInt64ToInt32_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_CheckedInt64ToInt32_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_CheckedInt64ToInt32_Test),
    pub Setup:
        unsafe fn(*mut RedundancyEliminationTest_CheckedInt64ToInt32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckedInt64ToInt32_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_CheckedInt64ToInt32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckedInt64ToInt32_Test_vtable {
        destroy: RedundancyEliminationTest_CheckedInt64ToInt32_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckedInt64ToInt32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckedInt64ToInt32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckedInt64ToInt32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckedInt64ToInt32_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckedInt64ToInt32
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_331, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_331,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            331,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_331 = rt::guard(gtest_trace_331);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_332, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_332,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            332,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_332 = rt::guard(gtest_trace_332);
                                    while !feedback2_done {
                                        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedInt64ToInt32(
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
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 340, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 341, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedInt64ToInt32(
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
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 346, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_14, Message);
                                                    rt::temp!(t_16, AssertHelper);
                                                    Message::ctor(t_14.p());
                                                    let a_15 = t_14.live() as *const Message;
                                                    AssertHelper::ctor(t_16.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 347, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_16.live(), a_15);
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

pub static RedundancyEliminationTest_CheckedInt64ToInt32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckedInt64ToInt32_Test_test_info_() {
    *RedundancyEliminationTest_CheckedInt64ToInt32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4a4c);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckedInt64ToInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                330,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                330,
            ),
            unique_ptr_4a4c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RedundancyEliminationTest_CheckedInt64ToInt32_Test>>(
                    TestFactoryImpl::<RedundancyEliminationTest_CheckedInt64ToInt32_Test>::internal_new_11282(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckedInt64ToInt32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// CheckedInt64ToTaggedSigned

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedInt64ToTaggedSigned_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedInt64ToTaggedSigned_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_CheckedInt64ToTaggedSigned_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckedInt64ToTaggedSigned_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckedInt64ToTaggedSigned_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_CheckedInt64ToTaggedSigned_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_CheckedInt64ToTaggedSigned_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_CheckedInt64ToTaggedSigned_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckedInt64ToTaggedSigned_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_CheckedInt64ToTaggedSigned_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckedInt64ToTaggedSigned_Test_vtable {
        destroy: RedundancyEliminationTest_CheckedInt64ToTaggedSigned_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckedInt64ToTaggedSigned_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckedInt64ToTaggedSigned_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckedInt64ToTaggedSigned_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckedInt64ToTaggedSigned_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckedInt64ToTaggedSigned
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_356, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_356,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            356,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_356 = rt::guard(gtest_trace_356);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_357, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_357,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            357,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_357 = rt::guard(gtest_trace_357);
                                    while !feedback2_done {
                                        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedInt64ToTaggedSigned(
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
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 366, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 367, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedInt64ToTaggedSigned(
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
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 373, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_14, Message);
                                                    rt::temp!(t_16, AssertHelper);
                                                    Message::ctor(t_14.p());
                                                    let a_15 = t_14.live() as *const Message;
                                                    AssertHelper::ctor(t_16.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 374, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_16.live(), a_15);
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

pub static RedundancyEliminationTest_CheckedInt64ToTaggedSigned_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckedInt64ToTaggedSigned_Test_test_info_() {
    *RedundancyEliminationTest_CheckedInt64ToTaggedSigned_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9573);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckedInt64ToTaggedSigned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                355,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                355,
            ),
            unique_ptr_9573::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RedundancyEliminationTest_CheckedInt64ToTaggedSigned_Test>,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_CheckedInt64ToTaggedSigned_Test,
                >::internal_new_d75fb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckedInt64ToTaggedSigned_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// CheckedTaggedSignedToInt32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedTaggedSignedToInt32_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedTaggedSignedToInt32_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedSignedToInt32_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedSignedToInt32_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedSignedToInt32_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedSignedToInt32_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedSignedToInt32_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_CheckedTaggedSignedToInt32_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckedTaggedSignedToInt32_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_CheckedTaggedSignedToInt32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckedTaggedSignedToInt32_Test_vtable {
        destroy: RedundancyEliminationTest_CheckedTaggedSignedToInt32_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckedTaggedSignedToInt32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckedTaggedSignedToInt32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckedTaggedSignedToInt32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckedTaggedSignedToInt32_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckedTaggedSignedToInt32
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_383, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_383,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            383,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_383 = rt::guard(gtest_trace_383);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_384, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_384,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            384,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_384 = rt::guard(gtest_trace_384);
                                    while !feedback2_done {
                                        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedTaggedSignedToInt32(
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
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 393, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 394, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedTaggedSignedToInt32(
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
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 400, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_14, Message);
                                                    rt::temp!(t_16, AssertHelper);
                                                    Message::ctor(t_14.p());
                                                    let a_15 = t_14.live() as *const Message;
                                                    AssertHelper::ctor(t_16.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 401, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_16.live(), a_15);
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

pub static RedundancyEliminationTest_CheckedTaggedSignedToInt32_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckedTaggedSignedToInt32_Test_test_info_() {
    *RedundancyEliminationTest_CheckedTaggedSignedToInt32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4f8d);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckedTaggedSignedToInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                382,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                382,
            ),
            unique_ptr_4f8d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RedundancyEliminationTest_CheckedTaggedSignedToInt32_Test>,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_CheckedTaggedSignedToInt32_Test,
                >::internal_new_5b6c1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckedTaggedSignedToInt32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// CheckedTaggedToFloat64

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedTaggedToFloat64_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedTaggedToFloat64_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToFloat64_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToFloat64_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToFloat64_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToFloat64_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToFloat64_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_CheckedTaggedToFloat64_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckedTaggedToFloat64_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_CheckedTaggedToFloat64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckedTaggedToFloat64_Test_vtable {
        destroy: RedundancyEliminationTest_CheckedTaggedToFloat64_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckedTaggedToFloat64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckedTaggedToFloat64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckedTaggedToFloat64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckedTaggedToFloat64_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckedTaggedToFloat64
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_410, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_410,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            410,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_410 = rt::guard(gtest_trace_410);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_411, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_411,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            411,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_411 = rt::guard(gtest_trace_411);
                                    while !feedback2_done {
                                        for mode in rt::values_in(kCheckTaggedInputModes.p()) {
                                            let mut mode_done = false;
                                            while !mode_done {
                                                {
                                                    rt::local!(gtest_trace_412, ScopedTrace);
                                                    {
                                                        rt::temp!(t_3, Message);
                                                        ScopedTrace::ctor_Message(gtest_trace_412, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 412, Message::op_shl_CheckTaggedInputMode(Message::op_shl_i8_array_ref::<4>(Message::op_shl_i8_array_ref::<5>({
                                                            Message::ctor(t_3.p());
                                                            t_3.live()
                                                        }, c"mode".as_ptr() as *const [i8; 5]), c" = ".as_ptr() as *const [i8; 4]), mode));
                                                    }
                                                    let _gtest_trace_412 = rt::guard(gtest_trace_412);
                                                    while !mode_done {
                                                        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
                                                        let mut effect =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        let control =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::CheckedTaggedToFloat64(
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
                                                        let r1 = RedundancyEliminationTest::Reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check1,
                                                        );
                                                        {
                                                            let mut gtest_are_ = AssertionResultExpectation {
                                                                assertion_result: AssertionResult::new_bool_0(
                                                                    r1.Changed(),
                                                                ),
                                                                expected_result: true,
                                                            };
                                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t_4, Message);
                                                                    rt::temp!(t_7, string);
                                                                    rt::temp!(t_6, AssertHelper);
                                                                    Message::ctor(t_4.p());
                                                                    let a_5 = t_4.live() as *const Message;
                                                                    AssertHelper::ctor_string_view(t_6.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 421, string::to_string_view({
                                                                        GetBoolAssertionFailureMessage(t_7.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                                        t_7.live()
                                                                    }));
                                                                    AssertHelper::op_assign(t_6.live(), a_5);
                                                                }
                                                                return;
                                                            }
                                                        }
                                                        {
                                                            let mut gtest_ar = rt::room!(AssertionResult);
                                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<
                                                                Node,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                c"r1.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r1.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t_8, Message);
                                                                    rt::temp!(t_10, AssertHelper);
                                                                    Message::ctor(t_8.p());
                                                                    let a_9 = t_8.live() as *const Message;
                                                                    AssertHelper::ctor(t_10.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 422, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::op_assign(t_10.live(), a_9);
                                                                }
                                                            }
                                                        }
                                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::CheckedTaggedToFloat64(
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
                                                        let r2 = RedundancyEliminationTest::Reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check2,
                                                        );
                                                        {
                                                            let mut gtest_are_ = AssertionResultExpectation {
                                                                assertion_result: AssertionResult::new_bool_0(
                                                                    r2.Changed(),
                                                                ),
                                                                expected_result: true,
                                                            };
                                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t_11, Message);
                                                                    rt::temp!(t_14, string);
                                                                    rt::temp!(t_13, AssertHelper);
                                                                    Message::ctor(t_11.p());
                                                                    let a_12 = t_11.live() as *const Message;
                                                                    AssertHelper::ctor_string_view(t_13.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 428, string::to_string_view({
                                                                        GetBoolAssertionFailureMessage(t_14.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                                        t_14.live()
                                                                    }));
                                                                    AssertHelper::op_assign(t_13.live(), a_12);
                                                                }
                                                                return;
                                                            }
                                                        }
                                                        {
                                                            let mut gtest_ar = rt::room!(AssertionResult);
                                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<
                                                                Node,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                c"r2.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r2.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t_15, Message);
                                                                    rt::temp!(t_17, AssertHelper);
                                                                    Message::ctor(t_15.p());
                                                                    let a_16 = t_15.live() as *const Message;
                                                                    AssertHelper::ctor(t_17.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 429, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::op_assign(t_17.live(), a_16);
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

pub static RedundancyEliminationTest_CheckedTaggedToFloat64_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckedTaggedToFloat64_Test_test_info_() {
    *RedundancyEliminationTest_CheckedTaggedToFloat64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2dc0_a2dc0);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckedTaggedToFloat64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                409,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                409,
            ),
            __Cr_unique_ptr_2dc0_a2dc0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RedundancyEliminationTest_CheckedTaggedToFloat64_Test>>(
                    TestFactoryImpl::<RedundancyEliminationTest_CheckedTaggedToFloat64_Test>::internal_new_9111f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckedTaggedToFloat64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64_Test),
    pub TearDown:
        unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64_Test),
    pub TestBody:
        unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_CheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_CheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64_Test_vtable {
        destroy: RedundancyEliminationTest_CheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_437, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_437,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            437,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_437 = rt::guard(gtest_trace_437);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_438, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_438,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            438,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_438 = rt::guard(gtest_trace_438);
                                    while !feedback2_done {
                                        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        // If the check passed for CheckTaggedInputMode::kNumber, it'll
                                        // also pass later for CheckTaggedInputMode::kNumberOrOddball.
                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedTaggedToFloat64(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                check_tagged_input_mode::kNumber,
                                                &raw const feedback1,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 450, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 451, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedTaggedToFloat64(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                check_tagged_input_mode::kNumberOrOddball,
                                                &raw const feedback2,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 458, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_14, Message);
                                                    rt::temp!(t_16, AssertHelper);
                                                    Message::ctor(t_14.p());
                                                    let a_15 = t_14.live() as *const Message;
                                                    AssertHelper::ctor(t_16.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 459, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_16.live(), a_15);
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

pub static RedundancyEliminationTest_CheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64_Test_test_info_()
{
    *RedundancyEliminationTest_CheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9bef);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                436,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                436,
            ),
            unique_ptr_9bef::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        RedundancyEliminationTest_CheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64_Test,
                    >,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_CheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64_Test,
                >::internal_new_00a66());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckedTaggedToFloat64SubsubmedByCheckedTaggedToFloat64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// CheckedTaggedToInt32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedTaggedToInt32_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedTaggedToInt32_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToInt32_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToInt32_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToInt32_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToInt32_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToInt32_Test),
    pub Setup:
        unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToInt32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckedTaggedToInt32_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_CheckedTaggedToInt32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckedTaggedToInt32_Test_vtable {
        destroy: RedundancyEliminationTest_CheckedTaggedToInt32_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckedTaggedToInt32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckedTaggedToInt32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckedTaggedToInt32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckedTaggedToInt32_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckedTaggedToInt32
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_468, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_468,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            468,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_468 = rt::guard(gtest_trace_468);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_469, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_469,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            469,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_469 = rt::guard(gtest_trace_469);
                                    while !feedback2_done {
                                        for mode in rt::values_in(kCheckForMinusZeroModes.p()) {
                                            let mut mode_done = false;
                                            while !mode_done {
                                                {
                                                    rt::local!(gtest_trace_470, ScopedTrace);
                                                    {
                                                        rt::temp!(t_3, Message);
                                                        ScopedTrace::ctor_Message(gtest_trace_470, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 470, Message::op_shl_CheckForMinusZeroMode(Message::op_shl_i8_array_ref::<4>(Message::op_shl_i8_array_ref::<5>({
                                                            Message::ctor(t_3.p());
                                                            t_3.live()
                                                        }, c"mode".as_ptr() as *const [i8; 5]), c" = ".as_ptr() as *const [i8; 4]), mode));
                                                    }
                                                    let _gtest_trace_470 = rt::guard(gtest_trace_470);
                                                    while !mode_done {
                                                        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
                                                        let mut effect =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        let control =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::CheckedTaggedToInt32(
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
                                                        let r1 = RedundancyEliminationTest::Reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check1,
                                                        );
                                                        {
                                                            let mut gtest_are_ = AssertionResultExpectation {
                                                                assertion_result: AssertionResult::new_bool_0(
                                                                    r1.Changed(),
                                                                ),
                                                                expected_result: true,
                                                            };
                                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t_4, Message);
                                                                    rt::temp!(t_7, string);
                                                                    rt::temp!(t_6, AssertHelper);
                                                                    Message::ctor(t_4.p());
                                                                    let a_5 = t_4.live() as *const Message;
                                                                    AssertHelper::ctor_string_view(t_6.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 479, string::to_string_view({
                                                                        GetBoolAssertionFailureMessage(t_7.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                                        t_7.live()
                                                                    }));
                                                                    AssertHelper::op_assign(t_6.live(), a_5);
                                                                }
                                                                return;
                                                            }
                                                        }
                                                        {
                                                            let mut gtest_ar = rt::room!(AssertionResult);
                                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<
                                                                Node,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                c"r1.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r1.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t_8, Message);
                                                                    rt::temp!(t_10, AssertHelper);
                                                                    Message::ctor(t_8.p());
                                                                    let a_9 = t_8.live() as *const Message;
                                                                    AssertHelper::ctor(t_10.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 480, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::op_assign(t_10.live(), a_9);
                                                                }
                                                            }
                                                        }
                                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::CheckedTaggedToInt32(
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
                                                        let r2 = RedundancyEliminationTest::Reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check2,
                                                        );
                                                        {
                                                            let mut gtest_are_ = AssertionResultExpectation {
                                                                assertion_result: AssertionResult::new_bool_0(
                                                                    r2.Changed(),
                                                                ),
                                                                expected_result: true,
                                                            };
                                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t_11, Message);
                                                                    rt::temp!(t_14, string);
                                                                    rt::temp!(t_13, AssertHelper);
                                                                    Message::ctor(t_11.p());
                                                                    let a_12 = t_11.live() as *const Message;
                                                                    AssertHelper::ctor_string_view(t_13.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 486, string::to_string_view({
                                                                        GetBoolAssertionFailureMessage(t_14.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                                        t_14.live()
                                                                    }));
                                                                    AssertHelper::op_assign(t_13.live(), a_12);
                                                                }
                                                                return;
                                                            }
                                                        }
                                                        {
                                                            let mut gtest_ar = rt::room!(AssertionResult);
                                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<
                                                                Node,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                c"r2.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r2.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t_15, Message);
                                                                    rt::temp!(t_17, AssertHelper);
                                                                    Message::ctor(t_15.p());
                                                                    let a_16 = t_15.live() as *const Message;
                                                                    AssertHelper::ctor(t_17.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 487, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::op_assign(t_17.live(), a_16);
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

pub static RedundancyEliminationTest_CheckedTaggedToInt32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckedTaggedToInt32_Test_test_info_() {
    *RedundancyEliminationTest_CheckedTaggedToInt32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8feb);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckedTaggedToInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                467,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                467,
            ),
            unique_ptr_8feb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RedundancyEliminationTest_CheckedTaggedToInt32_Test>>(
                    TestFactoryImpl::<RedundancyEliminationTest_CheckedTaggedToInt32_Test>::internal_new_8484c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckedTaggedToInt32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32_Test_vtable {
    pub destroy:
        unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32_Test),
    pub TearDown:
        unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32_Test),
    pub TestBody:
        unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_CheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32_Test_VTABLE: rt::Const<
    (rt::VTable<RedundancyEliminationTest_CheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32_Test_vtable {
        destroy: RedundancyEliminationTest_CheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_495, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_495,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            495,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_495 = rt::guard(gtest_trace_495);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_496, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_496,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            496,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_496 = rt::guard(gtest_trace_496);
                                    while !feedback2_done {
                                        for mode in rt::values_in(kCheckForMinusZeroModes.p()) {
                                            let mut mode_done = false;
                                            while !mode_done {
                                                {
                                                    rt::local!(gtest_trace_497, ScopedTrace);
                                                    {
                                                        rt::temp!(t_3, Message);
                                                        ScopedTrace::ctor_Message(gtest_trace_497, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 497, Message::op_shl_CheckForMinusZeroMode(Message::op_shl_i8_array_ref::<4>(Message::op_shl_i8_array_ref::<5>({
                                                            Message::ctor(t_3.p());
                                                            t_3.live()
                                                        }, c"mode".as_ptr() as *const [i8; 5]), c" = ".as_ptr() as *const [i8; 4]), mode));
                                                    }
                                                    let _gtest_trace_497 = rt::guard(gtest_trace_497);
                                                    while !mode_done {
                                                        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
                                                        let mut effect =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        let control =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::CheckedTaggedSignedToInt32(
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
                                                        let r1 = RedundancyEliminationTest::Reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check1,
                                                        );
                                                        {
                                                            let mut gtest_are_ = AssertionResultExpectation {
                                                                assertion_result: AssertionResult::new_bool_0(
                                                                    r1.Changed(),
                                                                ),
                                                                expected_result: true,
                                                            };
                                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t_4, Message);
                                                                    rt::temp!(t_7, string);
                                                                    rt::temp!(t_6, AssertHelper);
                                                                    Message::ctor(t_4.p());
                                                                    let a_5 = t_4.live() as *const Message;
                                                                    AssertHelper::ctor_string_view(t_6.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 506, string::to_string_view({
                                                                        GetBoolAssertionFailureMessage(t_7.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                                        t_7.live()
                                                                    }));
                                                                    AssertHelper::op_assign(t_6.live(), a_5);
                                                                }
                                                                return;
                                                            }
                                                        }
                                                        {
                                                            let mut gtest_ar = rt::room!(AssertionResult);
                                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<
                                                                Node,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                c"r1.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r1.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t_8, Message);
                                                                    rt::temp!(t_10, AssertHelper);
                                                                    Message::ctor(t_8.p());
                                                                    let a_9 = t_8.live() as *const Message;
                                                                    AssertHelper::ctor(t_10.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 507, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::op_assign(t_10.live(), a_9);
                                                                }
                                                            }
                                                        }
                                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::CheckedTaggedToInt32(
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
                                                        let r2 = RedundancyEliminationTest::Reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check2,
                                                        );
                                                        {
                                                            let mut gtest_are_ = AssertionResultExpectation {
                                                                assertion_result: AssertionResult::new_bool_0(
                                                                    r2.Changed(),
                                                                ),
                                                                expected_result: true,
                                                            };
                                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t_11, Message);
                                                                    rt::temp!(t_14, string);
                                                                    rt::temp!(t_13, AssertHelper);
                                                                    Message::ctor(t_11.p());
                                                                    let a_12 = t_11.live() as *const Message;
                                                                    AssertHelper::ctor_string_view(t_13.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 513, string::to_string_view({
                                                                        GetBoolAssertionFailureMessage(t_14.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                                        t_14.live()
                                                                    }));
                                                                    AssertHelper::op_assign(t_13.live(), a_12);
                                                                }
                                                                return;
                                                            }
                                                        }
                                                        {
                                                            let mut gtest_ar = rt::room!(AssertionResult);
                                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<
                                                                Node,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                c"r2.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r2.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t_15, Message);
                                                                    rt::temp!(t_17, AssertHelper);
                                                                    Message::ctor(t_15.p());
                                                                    let a_16 = t_15.live() as *const Message;
                                                                    AssertHelper::ctor(t_17.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 514, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::op_assign(t_17.live(), a_16);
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

pub static RedundancyEliminationTest_CheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32_Test_test_info_()
{
    *RedundancyEliminationTest_CheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2d04);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                494,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                494,
            ),
            unique_ptr_2d04::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        RedundancyEliminationTest_CheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32_Test,
                    >,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_CheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32_Test,
                >::internal_new_6db95());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckedTaggedToInt32SubsumedByCheckedTaggedSignedToInt32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// CheckedTaggedToInt64

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedTaggedToInt64_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedTaggedToInt64_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToInt64_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToInt64_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToInt64_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToInt64_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToInt64_Test),
    pub Setup:
        unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToInt64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckedTaggedToInt64_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_CheckedTaggedToInt64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckedTaggedToInt64_Test_vtable {
        destroy: RedundancyEliminationTest_CheckedTaggedToInt64_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckedTaggedToInt64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckedTaggedToInt64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckedTaggedToInt64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckedTaggedToInt64_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckedTaggedToInt64
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_524, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_524,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            524,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_524 = rt::guard(gtest_trace_524);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_525, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_525,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            525,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_525 = rt::guard(gtest_trace_525);
                                    while !feedback2_done {
                                        for mode in rt::values_in(kCheckForMinusZeroModes.p()) {
                                            let mut mode_done = false;
                                            while !mode_done {
                                                {
                                                    rt::local!(gtest_trace_526, ScopedTrace);
                                                    {
                                                        rt::temp!(t_3, Message);
                                                        ScopedTrace::ctor_Message(gtest_trace_526, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 526, Message::op_shl_CheckForMinusZeroMode(Message::op_shl_i8_array_ref::<4>(Message::op_shl_i8_array_ref::<5>({
                                                            Message::ctor(t_3.p());
                                                            t_3.live()
                                                        }, c"mode".as_ptr() as *const [i8; 5]), c" = ".as_ptr() as *const [i8; 4]), mode));
                                                    }
                                                    let _gtest_trace_526 = rt::guard(gtest_trace_526);
                                                    while !mode_done {
                                                        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
                                                        let mut effect =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        let control =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::CheckedTaggedToInt64(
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
                                                        let r1 = RedundancyEliminationTest::Reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check1,
                                                        );
                                                        {
                                                            let mut gtest_are_ = AssertionResultExpectation {
                                                                assertion_result: AssertionResult::new_bool_0(
                                                                    r1.Changed(),
                                                                ),
                                                                expected_result: true,
                                                            };
                                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t_4, Message);
                                                                    rt::temp!(t_7, string);
                                                                    rt::temp!(t_6, AssertHelper);
                                                                    Message::ctor(t_4.p());
                                                                    let a_5 = t_4.live() as *const Message;
                                                                    AssertHelper::ctor_string_view(t_6.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 535, string::to_string_view({
                                                                        GetBoolAssertionFailureMessage(t_7.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                                        t_7.live()
                                                                    }));
                                                                    AssertHelper::op_assign(t_6.live(), a_5);
                                                                }
                                                                return;
                                                            }
                                                        }
                                                        {
                                                            let mut gtest_ar = rt::room!(AssertionResult);
                                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<
                                                                Node,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                c"r1.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r1.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t_8, Message);
                                                                    rt::temp!(t_10, AssertHelper);
                                                                    Message::ctor(t_8.p());
                                                                    let a_9 = t_8.live() as *const Message;
                                                                    AssertHelper::ctor(t_10.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 536, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::op_assign(t_10.live(), a_9);
                                                                }
                                                            }
                                                        }
                                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::CheckedTaggedToInt64(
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
                                                        let r2 = RedundancyEliminationTest::Reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check2,
                                                        );
                                                        {
                                                            let mut gtest_are_ = AssertionResultExpectation {
                                                                assertion_result: AssertionResult::new_bool_0(
                                                                    r2.Changed(),
                                                                ),
                                                                expected_result: true,
                                                            };
                                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t_11, Message);
                                                                    rt::temp!(t_14, string);
                                                                    rt::temp!(t_13, AssertHelper);
                                                                    Message::ctor(t_11.p());
                                                                    let a_12 = t_11.live() as *const Message;
                                                                    AssertHelper::ctor_string_view(t_13.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 542, string::to_string_view({
                                                                        GetBoolAssertionFailureMessage(t_14.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                                        t_14.live()
                                                                    }));
                                                                    AssertHelper::op_assign(t_13.live(), a_12);
                                                                }
                                                                return;
                                                            }
                                                        }
                                                        {
                                                            let mut gtest_ar = rt::room!(AssertionResult);
                                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<
                                                                Node,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                c"r2.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r2.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t_15, Message);
                                                                    rt::temp!(t_17, AssertHelper);
                                                                    Message::ctor(t_15.p());
                                                                    let a_16 = t_15.live() as *const Message;
                                                                    AssertHelper::ctor(t_17.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 543, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::op_assign(t_17.live(), a_16);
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

pub static RedundancyEliminationTest_CheckedTaggedToInt64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckedTaggedToInt64_Test_test_info_() {
    *RedundancyEliminationTest_CheckedTaggedToInt64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9fc5);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckedTaggedToInt64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                523,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                523,
            ),
            unique_ptr_9fc5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RedundancyEliminationTest_CheckedTaggedToInt64_Test>>(
                    TestFactoryImpl::<RedundancyEliminationTest_CheckedTaggedToInt64_Test>::internal_new_5977a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckedTaggedToInt64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// CheckedTaggedToTaggedPointer

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedTaggedToTaggedPointer_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedTaggedToTaggedPointer_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToTaggedPointer_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToTaggedPointer_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToTaggedPointer_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToTaggedPointer_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToTaggedPointer_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_CheckedTaggedToTaggedPointer_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckedTaggedToTaggedPointer_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_CheckedTaggedToTaggedPointer_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckedTaggedToTaggedPointer_Test_vtable {
        destroy: RedundancyEliminationTest_CheckedTaggedToTaggedPointer_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckedTaggedToTaggedPointer_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckedTaggedToTaggedPointer_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckedTaggedToTaggedPointer_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckedTaggedToTaggedPointer_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckedTaggedToTaggedPointer
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_553, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_553,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            553,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_553 = rt::guard(gtest_trace_553);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_554, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_554,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            554,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_554 = rt::guard(gtest_trace_554);
                                    while !feedback2_done {
                                        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedTaggedToTaggedPointer(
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
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 563, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 564, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedTaggedToTaggedPointer(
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
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 570, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_14, Message);
                                                    rt::temp!(t_16, AssertHelper);
                                                    Message::ctor(t_14.p());
                                                    let a_15 = t_14.live() as *const Message;
                                                    AssertHelper::ctor(t_16.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 571, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_16.live(), a_15);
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

pub static RedundancyEliminationTest_CheckedTaggedToTaggedPointer_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckedTaggedToTaggedPointer_Test_test_info_() {
    *RedundancyEliminationTest_CheckedTaggedToTaggedPointer_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8a06);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckedTaggedToTaggedPointer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                552,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                552,
            ),
            unique_ptr_8a06::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RedundancyEliminationTest_CheckedTaggedToTaggedPointer_Test>,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_CheckedTaggedToTaggedPointer_Test,
                >::internal_new_590d3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckedTaggedToTaggedPointer_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// CheckedTaggedToTaggedSigned

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedTaggedToTaggedSigned_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedTaggedToTaggedSigned_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToTaggedSigned_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToTaggedSigned_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToTaggedSigned_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToTaggedSigned_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_CheckedTaggedToTaggedSigned_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_CheckedTaggedToTaggedSigned_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckedTaggedToTaggedSigned_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_CheckedTaggedToTaggedSigned_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckedTaggedToTaggedSigned_Test_vtable {
        destroy: RedundancyEliminationTest_CheckedTaggedToTaggedSigned_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckedTaggedToTaggedSigned_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckedTaggedToTaggedSigned_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckedTaggedToTaggedSigned_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckedTaggedToTaggedSigned_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckedTaggedToTaggedSigned
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_580, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_580,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            580,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_580 = rt::guard(gtest_trace_580);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_581, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_581,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            581,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_581 = rt::guard(gtest_trace_581);
                                    while !feedback2_done {
                                        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedTaggedToTaggedSigned(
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
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 590, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 591, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedTaggedToTaggedSigned(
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
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 597, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_14, Message);
                                                    rt::temp!(t_16, AssertHelper);
                                                    Message::ctor(t_14.p());
                                                    let a_15 = t_14.live() as *const Message;
                                                    AssertHelper::ctor(t_16.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 598, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_16.live(), a_15);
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

pub static RedundancyEliminationTest_CheckedTaggedToTaggedSigned_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckedTaggedToTaggedSigned_Test_test_info_() {
    *RedundancyEliminationTest_CheckedTaggedToTaggedSigned_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f72f);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckedTaggedToTaggedSigned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                579,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                579,
            ),
            unique_ptr_f72f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RedundancyEliminationTest_CheckedTaggedToTaggedSigned_Test>,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_CheckedTaggedToTaggedSigned_Test,
                >::internal_new_1fc8c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckedTaggedToTaggedSigned_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// CheckedTruncateTaggedToWord32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedTruncateTaggedToWord32_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedTruncateTaggedToWord32_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_CheckedTruncateTaggedToWord32_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckedTruncateTaggedToWord32_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckedTruncateTaggedToWord32_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_CheckedTruncateTaggedToWord32_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_CheckedTruncateTaggedToWord32_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_CheckedTruncateTaggedToWord32_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckedTruncateTaggedToWord32_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_CheckedTruncateTaggedToWord32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckedTruncateTaggedToWord32_Test_vtable {
        destroy: RedundancyEliminationTest_CheckedTruncateTaggedToWord32_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckedTruncateTaggedToWord32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckedTruncateTaggedToWord32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckedTruncateTaggedToWord32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckedTruncateTaggedToWord32_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckedTruncateTaggedToWord32
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_607, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_607,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            607,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_607 = rt::guard(gtest_trace_607);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_608, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_608,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            608,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_608 = rt::guard(gtest_trace_608);
                                    while !feedback2_done {
                                        for mode in rt::values_in(kCheckTaggedInputModes.p()) {
                                            let mut mode_done = false;
                                            while !mode_done {
                                                {
                                                    rt::local!(gtest_trace_609, ScopedTrace);
                                                    {
                                                        rt::temp!(t_3, Message);
                                                        ScopedTrace::ctor_Message(gtest_trace_609, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 609, Message::op_shl_CheckTaggedInputMode(Message::op_shl_i8_array_ref::<4>(Message::op_shl_i8_array_ref::<5>({
                                                            Message::ctor(t_3.p());
                                                            t_3.live()
                                                        }, c"mode".as_ptr() as *const [i8; 5]), c" = ".as_ptr() as *const [i8; 4]), mode));
                                                    }
                                                    let _gtest_trace_609 = rt::guard(gtest_trace_609);
                                                    while !mode_done {
                                                        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
                                                        let mut effect =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        let control =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::CheckedTruncateTaggedToWord32(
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
                                                        let r1 = RedundancyEliminationTest::Reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check1,
                                                        );
                                                        {
                                                            let mut gtest_are_ = AssertionResultExpectation {
                                                                assertion_result: AssertionResult::new_bool_0(
                                                                    r1.Changed(),
                                                                ),
                                                                expected_result: true,
                                                            };
                                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t_4, Message);
                                                                    rt::temp!(t_7, string);
                                                                    rt::temp!(t_6, AssertHelper);
                                                                    Message::ctor(t_4.p());
                                                                    let a_5 = t_4.live() as *const Message;
                                                                    AssertHelper::ctor_string_view(t_6.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 618, string::to_string_view({
                                                                        GetBoolAssertionFailureMessage(t_7.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                                        t_7.live()
                                                                    }));
                                                                    AssertHelper::op_assign(t_6.live(), a_5);
                                                                }
                                                                return;
                                                            }
                                                        }
                                                        {
                                                            let mut gtest_ar = rt::room!(AssertionResult);
                                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<
                                                                Node,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                c"r1.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r1.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t_8, Message);
                                                                    rt::temp!(t_10, AssertHelper);
                                                                    Message::ctor(t_8.p());
                                                                    let a_9 = t_8.live() as *const Message;
                                                                    AssertHelper::ctor(t_10.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 619, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::op_assign(t_10.live(), a_9);
                                                                }
                                                            }
                                                        }
                                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::CheckedTruncateTaggedToWord32(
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
                                                        let r2 = RedundancyEliminationTest::Reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check2,
                                                        );
                                                        {
                                                            let mut gtest_are_ = AssertionResultExpectation {
                                                                assertion_result: AssertionResult::new_bool_0(
                                                                    r2.Changed(),
                                                                ),
                                                                expected_result: true,
                                                            };
                                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t_11, Message);
                                                                    rt::temp!(t_14, string);
                                                                    rt::temp!(t_13, AssertHelper);
                                                                    Message::ctor(t_11.p());
                                                                    let a_12 = t_11.live() as *const Message;
                                                                    AssertHelper::ctor_string_view(t_13.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 625, string::to_string_view({
                                                                        GetBoolAssertionFailureMessage(t_14.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                                        t_14.live()
                                                                    }));
                                                                    AssertHelper::op_assign(t_13.live(), a_12);
                                                                }
                                                                return;
                                                            }
                                                        }
                                                        {
                                                            let mut gtest_ar = rt::room!(AssertionResult);
                                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<
                                                                Node,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                c"r2.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r2.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t_15, Message);
                                                                    rt::temp!(t_17, AssertHelper);
                                                                    Message::ctor(t_15.p());
                                                                    let a_16 = t_15.live() as *const Message;
                                                                    AssertHelper::ctor(t_17.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 626, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::op_assign(t_17.live(), a_16);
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

pub static RedundancyEliminationTest_CheckedTruncateTaggedToWord32_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckedTruncateTaggedToWord32_Test_test_info_() {
    *RedundancyEliminationTest_CheckedTruncateTaggedToWord32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c365_3c365);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckedTruncateTaggedToWord32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                606,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                606,
            ),
            __Cr_unique_ptr_c365_3c365::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RedundancyEliminationTest_CheckedTruncateTaggedToWord32_Test>,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_CheckedTruncateTaggedToWord32_Test,
                >::internal_new_3c27e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckedTruncateTaggedToWord32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32_Test_vtable {
    pub destroy: unsafe fn(
        *mut RedundancyEliminationTest_CheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32_Test,
    ),
    pub delete: unsafe fn(
        *mut RedundancyEliminationTest_CheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32_Test,
    ),
    pub SetUp: unsafe fn(
        *mut RedundancyEliminationTest_CheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32_Test,
    ),
    pub TearDown: unsafe fn(
        *mut RedundancyEliminationTest_CheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32_Test,
    ),
    pub TestBody: unsafe fn(
        *mut RedundancyEliminationTest_CheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32_Test,
    ),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_CheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32_Test_VTABLE: rt::Const<(rt::VTable<RedundancyEliminationTest_CheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32_Test_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: RedundancyEliminationTest_CheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32_Test_vtable { destroy: RedundancyEliminationTest_CheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32_Test::dtor, delete: |p0| unsafe {
        RedundancyEliminationTest_CheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32_Test::dtor(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) }, TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) }, TestBody: RedundancyEliminationTest_CheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32_Test::TestBody, Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) } } },
));

impl RedundancyEliminationTest_CheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) = &raw const RedundancyEliminationTest_CheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_634, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_634,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            634,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_634 = rt::guard(gtest_trace_634);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_635, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_635,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            635,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_635 = rt::guard(gtest_trace_635);
                                    while !feedback2_done {
                                        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        // If the check passed for CheckTaggedInputMode::kNumber, it'll
                                        // also pass later for CheckTaggedInputMode::kNumberOrOddball.
                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedTruncateTaggedToWord32(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                check_tagged_input_mode::kNumber,
                                                &raw const feedback1,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 647, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 648, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedTruncateTaggedToWord32(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                check_tagged_input_mode::kNumberOrOddball,
                                                &raw const feedback2,
                                            ),
                                            value,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 655, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_14, Message);
                                                    rt::temp!(t_16, AssertHelper);
                                                    Message::ctor(t_14.p());
                                                    let a_15 = t_14.live() as *const Message;
                                                    AssertHelper::ctor(t_16.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 656, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_16.live(), a_15);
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

pub static RedundancyEliminationTest_CheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32_Test_test_info_()
 {
    *RedundancyEliminationTest_CheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32_Test_test_info_
        .start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_11b1);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    633,
                );
                t_2.live()
            },
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                633,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                633,
            ),
            unique_ptr_11b1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RedundancyEliminationTest_CheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32_Test>>(TestFactoryImpl::<RedundancyEliminationTest_CheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32_Test>::internal_new_4b15f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckedTruncateTaggedToWord32SubsumedByCheckedTruncateTaggedToWord32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// CheckedUint32Bounds

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedUint32Bounds_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedUint32Bounds_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_CheckedUint32Bounds_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckedUint32Bounds_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckedUint32Bounds_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_CheckedUint32Bounds_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_CheckedUint32Bounds_Test),
    pub Setup:
        unsafe fn(*mut RedundancyEliminationTest_CheckedUint32Bounds_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckedUint32Bounds_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_CheckedUint32Bounds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckedUint32Bounds_Test_vtable {
        destroy: RedundancyEliminationTest_CheckedUint32Bounds_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckedUint32Bounds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckedUint32Bounds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckedUint32Bounds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckedUint32Bounds_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckedUint32Bounds
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_665, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_665,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            665,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_665 = rt::guard(gtest_trace_665);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_666, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_666,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            666,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_666 = rt::guard(gtest_trace_666);
                                    while !feedback2_done {
                                        let index = GraphTest::Parameter(this as *mut GraphTest, 0);
                                        let length = GraphTest::Parameter(this as *mut GraphTest, 1);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedUint32Bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                                Flags::<u8, u8>::base_new_c7c33(),
                                            ),
                                            index,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 676, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 677, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedUint32Bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                                Flags::<u8, u8>::base_new_c7c33(),
                                            ),
                                            index,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 683, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_14, Message);
                                                    rt::temp!(t_16, AssertHelper);
                                                    Message::ctor(t_14.p());
                                                    let a_15 = t_14.live() as *const Message;
                                                    AssertHelper::ctor(t_16.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 684, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_16.live(), a_15);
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

pub static RedundancyEliminationTest_CheckedUint32Bounds_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckedUint32Bounds_Test_test_info_() {
    *RedundancyEliminationTest_CheckedUint32Bounds_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b8e0);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckedUint32Bounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                664,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                664,
            ),
            unique_ptr_b8e0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RedundancyEliminationTest_CheckedUint32Bounds_Test>>(
                    TestFactoryImpl::<RedundancyEliminationTest_CheckedUint32Bounds_Test>::internal_new_a5336(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckedUint32Bounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// CheckedUint32ToInt32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedUint32ToInt32_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedUint32ToInt32_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_CheckedUint32ToInt32_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckedUint32ToInt32_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckedUint32ToInt32_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_CheckedUint32ToInt32_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_CheckedUint32ToInt32_Test),
    pub Setup:
        unsafe fn(*mut RedundancyEliminationTest_CheckedUint32ToInt32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckedUint32ToInt32_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_CheckedUint32ToInt32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckedUint32ToInt32_Test_vtable {
        destroy: RedundancyEliminationTest_CheckedUint32ToInt32_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckedUint32ToInt32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckedUint32ToInt32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckedUint32ToInt32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckedUint32ToInt32_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckedUint32ToInt32
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_693, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_693,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            693,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_693 = rt::guard(gtest_trace_693);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_694, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_694,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            694,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_694 = rt::guard(gtest_trace_694);
                                    while !feedback2_done {
                                        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedUint32ToInt32(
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
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 703, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 704, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedUint32ToInt32(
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
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 710, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_14, Message);
                                                    rt::temp!(t_16, AssertHelper);
                                                    Message::ctor(t_14.p());
                                                    let a_15 = t_14.live() as *const Message;
                                                    AssertHelper::ctor(t_16.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 711, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_16.live(), a_15);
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

pub static RedundancyEliminationTest_CheckedUint32ToInt32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckedUint32ToInt32_Test_test_info_() {
    *RedundancyEliminationTest_CheckedUint32ToInt32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f040);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckedUint32ToInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                692,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                692,
            ),
            unique_ptr_f040::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RedundancyEliminationTest_CheckedUint32ToInt32_Test>>(
                    TestFactoryImpl::<RedundancyEliminationTest_CheckedUint32ToInt32_Test>::internal_new_734b4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckedUint32ToInt32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// CheckedUint32ToTaggedSigned

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedUint32ToTaggedSigned_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedUint32ToTaggedSigned_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_CheckedUint32ToTaggedSigned_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckedUint32ToTaggedSigned_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckedUint32ToTaggedSigned_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_CheckedUint32ToTaggedSigned_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_CheckedUint32ToTaggedSigned_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_CheckedUint32ToTaggedSigned_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckedUint32ToTaggedSigned_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_CheckedUint32ToTaggedSigned_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckedUint32ToTaggedSigned_Test_vtable {
        destroy: RedundancyEliminationTest_CheckedUint32ToTaggedSigned_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckedUint32ToTaggedSigned_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckedUint32ToTaggedSigned_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckedUint32ToTaggedSigned_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckedUint32ToTaggedSigned_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckedUint32ToTaggedSigned
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_720, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_720,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            720,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_720 = rt::guard(gtest_trace_720);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_721, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_721,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            721,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_721 = rt::guard(gtest_trace_721);
                                    while !feedback2_done {
                                        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedUint32ToTaggedSigned(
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
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 730, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 731, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedUint32ToTaggedSigned(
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
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 737, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_14, Message);
                                                    rt::temp!(t_16, AssertHelper);
                                                    Message::ctor(t_14.p());
                                                    let a_15 = t_14.live() as *const Message;
                                                    AssertHelper::ctor(t_16.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 738, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_16.live(), a_15);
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

pub static RedundancyEliminationTest_CheckedUint32ToTaggedSigned_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckedUint32ToTaggedSigned_Test_test_info_() {
    *RedundancyEliminationTest_CheckedUint32ToTaggedSigned_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_99f6);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckedUint32ToTaggedSigned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                719,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                719,
            ),
            unique_ptr_99f6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RedundancyEliminationTest_CheckedUint32ToTaggedSigned_Test>,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_CheckedUint32ToTaggedSigned_Test,
                >::internal_new_12dcd());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckedUint32ToTaggedSigned_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// CheckedUint64Bounds

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedUint64Bounds_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedUint64Bounds_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_CheckedUint64Bounds_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckedUint64Bounds_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckedUint64Bounds_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_CheckedUint64Bounds_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_CheckedUint64Bounds_Test),
    pub Setup:
        unsafe fn(*mut RedundancyEliminationTest_CheckedUint64Bounds_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckedUint64Bounds_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_CheckedUint64Bounds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckedUint64Bounds_Test_vtable {
        destroy: RedundancyEliminationTest_CheckedUint64Bounds_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckedUint64Bounds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckedUint64Bounds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckedUint64Bounds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckedUint64Bounds_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckedUint64Bounds
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_747, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_747,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            747,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_747 = rt::guard(gtest_trace_747);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_748, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_748,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            748,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_748 = rt::guard(gtest_trace_748);
                                    while !feedback2_done {
                                        let index = GraphTest::Parameter(this as *mut GraphTest, 0);
                                        let length = GraphTest::Parameter(this as *mut GraphTest, 1);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedUint64Bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                                Flags::<u8, u8>::base_new_c7c33(),
                                            ),
                                            index,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 758, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 759, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedUint64Bounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                                Flags::<u8, u8>::base_new_c7c33(),
                                            ),
                                            index,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 765, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_14, Message);
                                                    rt::temp!(t_16, AssertHelper);
                                                    Message::ctor(t_14.p());
                                                    let a_15 = t_14.live() as *const Message;
                                                    AssertHelper::ctor(t_16.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 766, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_16.live(), a_15);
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

pub static RedundancyEliminationTest_CheckedUint64Bounds_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckedUint64Bounds_Test_test_info_() {
    *RedundancyEliminationTest_CheckedUint64Bounds_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f5d3);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckedUint64Bounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                746,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                746,
            ),
            unique_ptr_f5d3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RedundancyEliminationTest_CheckedUint64Bounds_Test>>(
                    TestFactoryImpl::<RedundancyEliminationTest_CheckedUint64Bounds_Test>::internal_new_1413b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckedUint64Bounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// CheckedUint64ToInt32

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedUint64ToInt32_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedUint64ToInt32_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_CheckedUint64ToInt32_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckedUint64ToInt32_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckedUint64ToInt32_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_CheckedUint64ToInt32_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_CheckedUint64ToInt32_Test),
    pub Setup:
        unsafe fn(*mut RedundancyEliminationTest_CheckedUint64ToInt32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckedUint64ToInt32_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_CheckedUint64ToInt32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckedUint64ToInt32_Test_vtable {
        destroy: RedundancyEliminationTest_CheckedUint64ToInt32_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckedUint64ToInt32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckedUint64ToInt32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckedUint64ToInt32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckedUint64ToInt32_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckedUint64ToInt32
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_775, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_775,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            775,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_775 = rt::guard(gtest_trace_775);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_776, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_776,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            776,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_776 = rt::guard(gtest_trace_776);
                                    while !feedback2_done {
                                        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedUint64ToInt32(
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
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 785, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 786, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedUint64ToInt32(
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
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 792, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_14, Message);
                                                    rt::temp!(t_16, AssertHelper);
                                                    Message::ctor(t_14.p());
                                                    let a_15 = t_14.live() as *const Message;
                                                    AssertHelper::ctor(t_16.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 793, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_16.live(), a_15);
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

pub static RedundancyEliminationTest_CheckedUint64ToInt32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckedUint64ToInt32_Test_test_info_() {
    *RedundancyEliminationTest_CheckedUint64ToInt32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e5d0);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckedUint64ToInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                774,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                774,
            ),
            unique_ptr_e5d0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RedundancyEliminationTest_CheckedUint64ToInt32_Test>>(
                    TestFactoryImpl::<RedundancyEliminationTest_CheckedUint64ToInt32_Test>::internal_new_ce01a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckedUint64ToInt32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// CheckedUint64ToTaggedSigned

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedUint64ToTaggedSigned_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_CheckedUint64ToTaggedSigned_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_CheckedUint64ToTaggedSigned_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_CheckedUint64ToTaggedSigned_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_CheckedUint64ToTaggedSigned_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_CheckedUint64ToTaggedSigned_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_CheckedUint64ToTaggedSigned_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_CheckedUint64ToTaggedSigned_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_CheckedUint64ToTaggedSigned_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_CheckedUint64ToTaggedSigned_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_CheckedUint64ToTaggedSigned_Test_vtable {
        destroy: RedundancyEliminationTest_CheckedUint64ToTaggedSigned_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_CheckedUint64ToTaggedSigned_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_CheckedUint64ToTaggedSigned_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_CheckedUint64ToTaggedSigned_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_CheckedUint64ToTaggedSigned_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // CheckedUint64ToTaggedSigned
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_802, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_802,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            802,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_802 = rt::guard(gtest_trace_802);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_803, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_803,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            803,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_803 = rt::guard(gtest_trace_803);
                                    while !feedback2_done {
                                        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedUint64ToTaggedSigned(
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
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 812, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 813, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckedUint64ToTaggedSigned(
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
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 819, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r2.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_14, Message);
                                                    rt::temp!(t_16, AssertHelper);
                                                    Message::ctor(t_14.p());
                                                    let a_15 = t_14.live() as *const Message;
                                                    AssertHelper::ctor(t_16.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 820, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_16.live(), a_15);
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

pub static RedundancyEliminationTest_CheckedUint64ToTaggedSigned_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_CheckedUint64ToTaggedSigned_Test_test_info_() {
    *RedundancyEliminationTest_CheckedUint64ToTaggedSigned_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_28a7);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckedUint64ToTaggedSigned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                801,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                801,
            ),
            unique_ptr_28a7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RedundancyEliminationTest_CheckedUint64ToTaggedSigned_Test>,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_CheckedUint64ToTaggedSigned_Test,
                >::internal_new_168ab());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_CheckedUint64ToTaggedSigned_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// SpeculativeNumberEqual

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsBetterType_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsBetterType_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsBetterType_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsBetterType_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsBetterType_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsBetterType_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsBetterType_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsBetterType_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsBetterType_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsBetterType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsBetterType_Test_vtable {
        destroy: RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsBetterType_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsBetterType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsBetterType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsBetterType_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsBetterType_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // SpeculativeNumberEqual
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, Typer);
        Typer::ctor(
            typer,
            GraphTest::broker(this as *mut GraphTest),
            Flags::<u8, u8>::base_new_T_a7beb(Typer::kNoFlags),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
        );
        let _typer = rt::guard(typer);
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_831, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_831,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            831,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_831 = rt::guard(gtest_trace_831);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_832, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_832,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            832,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_832 = rt::guard(gtest_trace_832);
                                    while !feedback2_done {
                                        let lhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
                                        let rhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 1);
                                        let length =
                                            GraphTest::Parameter_Type(this as *mut GraphTest, Type::Unsigned31(), 2);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckBounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                                Flags::<u8, u8>::base_new_c7c33(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 842, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 843, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckBounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                                Flags::<u8, u8>::base_new_c7c33(),
                                            ),
                                            rhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 848, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r2.replacement()".as_ptr(),
                                                c"check2".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check2,
                                            );
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_14, Message);
                                                    rt::temp!(t_16, AssertHelper);
                                                    Message::ctor(t_14.p());
                                                    let a_15 = t_14.live() as *const Message;
                                                    AssertHelper::ctor(t_16.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 849, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_16.live(), a_15);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::SpeculativeNumberEqual(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                number_operation_hint::kSignedSmall,
                                            ),
                                            lhs,
                                            rhs,
                                            effect,
                                            control,
                                        );
                                        let cmp3 = effect;
                                        let r3 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            cmp3,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r3.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_17, Message);
                                                    rt::temp!(t_20, string);
                                                    rt::temp!(t_19, AssertHelper);
                                                    Message::ctor(t_17.p());
                                                    let a_18 = t_17.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_19.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 856, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_20.p(), &raw const gtest_are_.assertion_result, c"r3.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_20.live()
                                                    }));
                                                    AssertHelper::op_assign(t_19.live(), a_18);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            {
                                                rt::temp!(t_23, Matcher_NumberOperationHint);
                                                rt::temp!(t_24, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_25, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_26, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_27, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_22, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_21, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_21.p(), {
                                                    IsSpeculativeNumberEqual(
                                                        t_22.p(),
                                                        {
                                                            Matcher_NumberOperationHint::ctor(
                                                                t_23.p(),
                                                                number_operation_hint::kSignedSmall,
                                                            );
                                                            t_23.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_24.p(),
                                                                check1,
                                                            );
                                                            t_24.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_25.p(),
                                                                check2,
                                                            );
                                                            t_25.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_26.p(), unused__.p());
                                                            t_26.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_27.p(), unused__.p());
                                                            t_27.live()
                                                        },
                                                    );
                                                    t_22.live()
                                                });
                                                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_21.live(), c"r3.replacement()".as_ptr(), &r3.replacement());
                                            }
                                            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_28, Message);
                                                    rt::temp!(t_30, AssertHelper);
                                                    Message::ctor(t_28.p());
                                                    let a_29 = t_28.live() as *const Message;
                                                    AssertHelper::ctor(t_30.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 859, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_30.live(), a_29);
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

pub static RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsBetterType_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsBetterType_Test_test_info_() {
    *RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsBetterType_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7218);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpeculativeNumberEqualWithCheckBoundsBetterType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                829,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                829,
            ),
            unique_ptr_7218::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsBetterType_Test>,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsBetterType_Test,
                >::internal_new_b20fe());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsBetterType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsSameType_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsSameType_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsSameType_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsSameType_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsSameType_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsSameType_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsSameType_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsSameType_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsSameType_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsSameType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsSameType_Test_vtable {
        destroy: RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsSameType_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsSameType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsSameType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsSameType_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsSameType_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, Typer);
        Typer::ctor(
            typer,
            GraphTest::broker(this as *mut GraphTest),
            Flags::<u8, u8>::base_new_T_a7beb(Typer::kNoFlags),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
        );
        let _typer = rt::guard(typer);
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_867, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_867,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            867,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_867 = rt::guard(gtest_trace_867);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_868, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_868,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            868,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_868 = rt::guard(gtest_trace_868);
                                    while !feedback2_done {
                                        let lhs =
                                            GraphTest::Parameter_Type(this as *mut GraphTest, Type::UnsignedSmall(), 0);
                                        let rhs =
                                            GraphTest::Parameter_Type(this as *mut GraphTest, Type::UnsignedSmall(), 1);
                                        let length =
                                            GraphTest::Parameter_Type(this as *mut GraphTest, Type::Unsigned31(), 2);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckBounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                                Flags::<u8, u8>::base_new_c7c33(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 878, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 879, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckBounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                                Flags::<u8, u8>::base_new_c7c33(),
                                            ),
                                            rhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 884, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r2.replacement()".as_ptr(),
                                                c"check2".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check2,
                                            );
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_14, Message);
                                                    rt::temp!(t_16, AssertHelper);
                                                    Message::ctor(t_14.p());
                                                    let a_15 = t_14.live() as *const Message;
                                                    AssertHelper::ctor(t_16.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 885, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_16.live(), a_15);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::SpeculativeNumberEqual(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                number_operation_hint::kSignedSmall,
                                            ),
                                            lhs,
                                            rhs,
                                            effect,
                                            control,
                                        );
                                        let cmp3 = effect;
                                        let r3 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            cmp3,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r3.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_17, Message);
                                                    rt::temp!(t_20, string);
                                                    rt::temp!(t_19, AssertHelper);
                                                    Message::ctor(t_17.p());
                                                    let a_18 = t_17.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_19.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 892, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_20.p(), &raw const gtest_are_.assertion_result, c"r3.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_20.live()
                                                    }));
                                                    AssertHelper::op_assign(t_19.live(), a_18);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            {
                                                rt::temp!(t_23, Matcher_NumberOperationHint);
                                                rt::temp!(t_24, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_25, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_26, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_27, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_22, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_21, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_21.p(), {
                                                    IsSpeculativeNumberEqual(
                                                        t_22.p(),
                                                        {
                                                            Matcher_NumberOperationHint::ctor(
                                                                t_23.p(),
                                                                number_operation_hint::kSignedSmall,
                                                            );
                                                            t_23.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_24.p(),
                                                                lhs,
                                                            );
                                                            t_24.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_25.p(),
                                                                rhs,
                                                            );
                                                            t_25.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_26.p(), unused__.p());
                                                            t_26.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_27.p(), unused__.p());
                                                            t_27.live()
                                                        },
                                                    );
                                                    t_22.live()
                                                });
                                                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_21.live(), c"r3.replacement()".as_ptr(), &r3.replacement());
                                            }
                                            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_28, Message);
                                                    rt::temp!(t_30, AssertHelper);
                                                    Message::ctor(t_28.p());
                                                    let a_29 = t_28.live() as *const Message;
                                                    AssertHelper::ctor(t_30.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 895, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_30.live(), a_29);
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

pub static RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsSameType_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsSameType_Test_test_info_() {
    *RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsSameType_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c488);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpeculativeNumberEqualWithCheckBoundsSameType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                865,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                865,
            ),
            unique_ptr_c488::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsSameType_Test>,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsSameType_Test,
                >::internal_new_8b569());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_SpeculativeNumberEqualWithCheckBoundsSameType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// SpeculativeNumberLessThan

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsBetterType_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsBetterType_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsBetterType_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsBetterType_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsBetterType_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsBetterType_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsBetterType_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsBetterType_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsBetterType_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsBetterType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsBetterType_Test_vtable {
        destroy: RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsBetterType_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsBetterType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsBetterType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsBetterType_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsBetterType_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // SpeculativeNumberLessThan
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, Typer);
        Typer::ctor(
            typer,
            GraphTest::broker(this as *mut GraphTest),
            Flags::<u8, u8>::base_new_T_a7beb(Typer::kNoFlags),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
        );
        let _typer = rt::guard(typer);
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_906, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_906,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            906,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_906 = rt::guard(gtest_trace_906);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_907, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_907,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            907,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_907 = rt::guard(gtest_trace_907);
                                    while !feedback2_done {
                                        let lhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
                                        let rhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 1);
                                        let length =
                                            GraphTest::Parameter_Type(this as *mut GraphTest, Type::Unsigned31(), 2);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckBounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                                Flags::<u8, u8>::base_new_c7c33(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 917, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 918, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckBounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                                Flags::<u8, u8>::base_new_c7c33(),
                                            ),
                                            rhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 923, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r2.replacement()".as_ptr(),
                                                c"check2".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check2,
                                            );
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_14, Message);
                                                    rt::temp!(t_16, AssertHelper);
                                                    Message::ctor(t_14.p());
                                                    let a_15 = t_14.live() as *const Message;
                                                    AssertHelper::ctor(t_16.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 924, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_16.live(), a_15);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::SpeculativeNumberLessThan(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                number_operation_hint::kSignedSmall,
                                            ),
                                            lhs,
                                            rhs,
                                            effect,
                                            control,
                                        );
                                        let cmp3 = effect;
                                        let r3 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            cmp3,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r3.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_17, Message);
                                                    rt::temp!(t_20, string);
                                                    rt::temp!(t_19, AssertHelper);
                                                    Message::ctor(t_17.p());
                                                    let a_18 = t_17.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_19.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 931, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_20.p(), &raw const gtest_are_.assertion_result, c"r3.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_20.live()
                                                    }));
                                                    AssertHelper::op_assign(t_19.live(), a_18);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            {
                                                rt::temp!(t_23, Matcher_NumberOperationHint);
                                                rt::temp!(t_24, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_25, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_26, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_27, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_22, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_21, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_21.p(), {
                                                    IsSpeculativeNumberLessThan(
                                                        t_22.p(),
                                                        {
                                                            Matcher_NumberOperationHint::ctor(
                                                                t_23.p(),
                                                                number_operation_hint::kSignedSmall,
                                                            );
                                                            t_23.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_24.p(),
                                                                check1,
                                                            );
                                                            t_24.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_25.p(),
                                                                check2,
                                                            );
                                                            t_25.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_26.p(), unused__.p());
                                                            t_26.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_27.p(), unused__.p());
                                                            t_27.live()
                                                        },
                                                    );
                                                    t_22.live()
                                                });
                                                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_21.live(), c"r3.replacement()".as_ptr(), &r3.replacement());
                                            }
                                            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_28, Message);
                                                    rt::temp!(t_30, AssertHelper);
                                                    Message::ctor(t_28.p());
                                                    let a_29 = t_28.live() as *const Message;
                                                    AssertHelper::ctor(t_30.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 934, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_30.live(), a_29);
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

pub static RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsBetterType_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsBetterType_Test_test_info_() {
    *RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsBetterType_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a3c6);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpeculativeNumberLessThanWithCheckBoundsBetterType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                904,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                904,
            ),
            unique_ptr_a3c6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsBetterType_Test>,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsBetterType_Test,
                >::internal_new_c841d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsBetterType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsSameType_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsSameType_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsSameType_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsSameType_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsSameType_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsSameType_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsSameType_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsSameType_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsSameType_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsSameType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsSameType_Test_vtable {
        destroy: RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsSameType_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsSameType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsSameType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsSameType_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsSameType_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, Typer);
        Typer::ctor(
            typer,
            GraphTest::broker(this as *mut GraphTest),
            Flags::<u8, u8>::base_new_T_a7beb(Typer::kNoFlags),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
        );
        let _typer = rt::guard(typer);
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_942, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_942,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            942,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_942 = rt::guard(gtest_trace_942);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_943, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_943,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            943,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_943 = rt::guard(gtest_trace_943);
                                    while !feedback2_done {
                                        let lhs =
                                            GraphTest::Parameter_Type(this as *mut GraphTest, Type::UnsignedSmall(), 0);
                                        let rhs =
                                            GraphTest::Parameter_Type(this as *mut GraphTest, Type::UnsignedSmall(), 1);
                                        let length =
                                            GraphTest::Parameter_Type(this as *mut GraphTest, Type::Unsigned31(), 2);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckBounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                                Flags::<u8, u8>::base_new_c7c33(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 953, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 954, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckBounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                                Flags::<u8, u8>::base_new_c7c33(),
                                            ),
                                            rhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 959, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r2.replacement()".as_ptr(),
                                                c"check2".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check2,
                                            );
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_14, Message);
                                                    rt::temp!(t_16, AssertHelper);
                                                    Message::ctor(t_14.p());
                                                    let a_15 = t_14.live() as *const Message;
                                                    AssertHelper::ctor(t_16.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 960, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_16.live(), a_15);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::SpeculativeNumberLessThan(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                number_operation_hint::kSignedSmall,
                                            ),
                                            lhs,
                                            rhs,
                                            effect,
                                            control,
                                        );
                                        let cmp3 = effect;
                                        let r3 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            cmp3,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r3.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_17, Message);
                                                    rt::temp!(t_20, string);
                                                    rt::temp!(t_19, AssertHelper);
                                                    Message::ctor(t_17.p());
                                                    let a_18 = t_17.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_19.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 967, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_20.p(), &raw const gtest_are_.assertion_result, c"r3.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_20.live()
                                                    }));
                                                    AssertHelper::op_assign(t_19.live(), a_18);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            {
                                                rt::temp!(t_23, Matcher_NumberOperationHint);
                                                rt::temp!(t_24, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_25, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_26, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_27, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_22, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_21, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_21.p(), {
                                                    IsSpeculativeNumberLessThan(
                                                        t_22.p(),
                                                        {
                                                            Matcher_NumberOperationHint::ctor(
                                                                t_23.p(),
                                                                number_operation_hint::kSignedSmall,
                                                            );
                                                            t_23.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_24.p(),
                                                                lhs,
                                                            );
                                                            t_24.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_25.p(),
                                                                rhs,
                                                            );
                                                            t_25.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_26.p(), unused__.p());
                                                            t_26.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_27.p(), unused__.p());
                                                            t_27.live()
                                                        },
                                                    );
                                                    t_22.live()
                                                });
                                                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_21.live(), c"r3.replacement()".as_ptr(), &r3.replacement());
                                            }
                                            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_28, Message);
                                                    rt::temp!(t_30, AssertHelper);
                                                    Message::ctor(t_28.p());
                                                    let a_29 = t_28.live() as *const Message;
                                                    AssertHelper::ctor(t_30.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 970, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_30.live(), a_29);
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

pub static RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsSameType_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsSameType_Test_test_info_() {
    *RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsSameType_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aefc);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpeculativeNumberLessThanWithCheckBoundsSameType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                940,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                940,
            ),
            unique_ptr_aefc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsSameType_Test>,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsSameType_Test,
                >::internal_new_b900a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_SpeculativeNumberLessThanWithCheckBoundsSameType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// SpeculativeNumberLessThanOrEqual

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsBetterType_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsBetterType_Test_vtable {
    pub destroy:
        unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsBetterType_Test),
    pub delete:
        unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsBetterType_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsBetterType_Test),
    pub TearDown:
        unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsBetterType_Test),
    pub TestBody:
        unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsBetterType_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsBetterType_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsBetterType_Test_VTABLE: rt::Const<
    (rt::VTable<RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsBetterType_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsBetterType_Test_vtable {
        destroy: RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsBetterType_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsBetterType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsBetterType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsBetterType_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsBetterType_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // SpeculativeNumberLessThanOrEqual
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, Typer);
        Typer::ctor(
            typer,
            GraphTest::broker(this as *mut GraphTest),
            Flags::<u8, u8>::base_new_T_a7beb(Typer::kNoFlags),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
        );
        let _typer = rt::guard(typer);
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_981, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_981,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            981,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_981 = rt::guard(gtest_trace_981);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_982, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_982,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            982,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_982 = rt::guard(gtest_trace_982);
                                    while !feedback2_done {
                                        let lhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
                                        let rhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 1);
                                        let length =
                                            GraphTest::Parameter_Type(this as *mut GraphTest, Type::Unsigned31(), 2);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckBounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                                Flags::<u8, u8>::base_new_c7c33(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 992, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 993, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckBounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                                Flags::<u8, u8>::base_new_c7c33(),
                                            ),
                                            rhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 998, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r2.replacement()".as_ptr(),
                                                c"check2".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check2,
                                            );
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_14, Message);
                                                    rt::temp!(t_16, AssertHelper);
                                                    Message::ctor(t_14.p());
                                                    let a_15 = t_14.live() as *const Message;
                                                    AssertHelper::ctor(t_16.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 999, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_16.live(), a_15);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::SpeculativeNumberLessThanOrEqual(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                number_operation_hint::kSignedSmall,
                                            ),
                                            lhs,
                                            rhs,
                                            effect,
                                            control,
                                        );
                                        let cmp3 = effect;
                                        let r3 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            cmp3,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r3.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_17, Message);
                                                    rt::temp!(t_20, string);
                                                    rt::temp!(t_19, AssertHelper);
                                                    Message::ctor(t_17.p());
                                                    let a_18 = t_17.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_19.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 1006, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_20.p(), &raw const gtest_are_.assertion_result, c"r3.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_20.live()
                                                    }));
                                                    AssertHelper::op_assign(t_19.live(), a_18);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            {
                                                rt::temp!(t_23, Matcher_NumberOperationHint);
                                                rt::temp!(t_24, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_25, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_26, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_27, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_22, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_21, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_21.p(), {
                                                    IsSpeculativeNumberLessThanOrEqual(
                                                        t_22.p(),
                                                        {
                                                            Matcher_NumberOperationHint::ctor(
                                                                t_23.p(),
                                                                number_operation_hint::kSignedSmall,
                                                            );
                                                            t_23.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_24.p(),
                                                                check1,
                                                            );
                                                            t_24.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_25.p(),
                                                                check2,
                                                            );
                                                            t_25.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_26.p(), unused__.p());
                                                            t_26.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_27.p(), unused__.p());
                                                            t_27.live()
                                                        },
                                                    );
                                                    t_22.live()
                                                });
                                                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_21.live(), c"r3.replacement()".as_ptr(), &r3.replacement());
                                            }
                                            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_28, Message);
                                                    rt::temp!(t_30, AssertHelper);
                                                    Message::ctor(t_28.p());
                                                    let a_29 = t_28.live() as *const Message;
                                                    AssertHelper::ctor(t_30.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1009, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_30.live(), a_29);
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

pub static RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsBetterType_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsBetterType_Test_test_info_()
 {
    *RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsBetterType_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7c6c);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpeculativeNumberLessThanOrEqualWithCheckBoundsBetterType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                979,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                979,
            ),
            unique_ptr_7c6c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsBetterType_Test,
                    >,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsBetterType_Test,
                >::internal_new_0516b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsBetterType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsSameType_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsSameType_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsSameType_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsSameType_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsSameType_Test),
    pub TearDown:
        unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsSameType_Test),
    pub TestBody:
        unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsSameType_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsSameType_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsSameType_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsSameType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsSameType_Test_vtable {
        destroy: RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsSameType_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsSameType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsSameType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsSameType_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsSameType_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, Typer);
        Typer::ctor(
            typer,
            GraphTest::broker(this as *mut GraphTest),
            Flags::<u8, u8>::base_new_T_a7beb(Typer::kNoFlags),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
        );
        let _typer = rt::guard(typer);
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_1017, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_1017,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            1017,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_1017 = rt::guard(gtest_trace_1017);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_1018, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_1018,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            1018,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_1018 = rt::guard(gtest_trace_1018);
                                    while !feedback2_done {
                                        let lhs =
                                            GraphTest::Parameter_Type(this as *mut GraphTest, Type::UnsignedSmall(), 0);
                                        let rhs =
                                            GraphTest::Parameter_Type(this as *mut GraphTest, Type::UnsignedSmall(), 1);
                                        let length =
                                            GraphTest::Parameter_Type(this as *mut GraphTest, Type::Unsigned31(), 2);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckBounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback1,
                                                Flags::<u8, u8>::base_new_c7c33(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 1028, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1029, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckBounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback2,
                                                Flags::<u8, u8>::base_new_c7c33(),
                                            ),
                                            rhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check2 = effect;
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 1034, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r2.replacement()".as_ptr(),
                                                c"check2".as_ptr(),
                                                &r2.replacement(),
                                                &raw const check2,
                                            );
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_14, Message);
                                                    rt::temp!(t_16, AssertHelper);
                                                    Message::ctor(t_14.p());
                                                    let a_15 = t_14.live() as *const Message;
                                                    AssertHelper::ctor(t_16.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1035, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_16.live(), a_15);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::SpeculativeNumberLessThanOrEqual(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                number_operation_hint::kSignedSmall,
                                            ),
                                            lhs,
                                            rhs,
                                            effect,
                                            control,
                                        );
                                        let cmp3 = effect;
                                        let r3 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            cmp3,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r3.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_17, Message);
                                                    rt::temp!(t_20, string);
                                                    rt::temp!(t_19, AssertHelper);
                                                    Message::ctor(t_17.p());
                                                    let a_18 = t_17.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_19.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 1042, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_20.p(), &raw const gtest_are_.assertion_result, c"r3.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_20.live()
                                                    }));
                                                    AssertHelper::op_assign(t_19.live(), a_18);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            {
                                                rt::temp!(t_23, Matcher_NumberOperationHint);
                                                rt::temp!(t_24, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_25, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_26, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_27, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_22, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_21, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_21.p(), {
                                                    IsSpeculativeNumberLessThanOrEqual(
                                                        t_22.p(),
                                                        {
                                                            Matcher_NumberOperationHint::ctor(
                                                                t_23.p(),
                                                                number_operation_hint::kSignedSmall,
                                                            );
                                                            t_23.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_24.p(),
                                                                lhs,
                                                            );
                                                            t_24.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_25.p(),
                                                                rhs,
                                                            );
                                                            t_25.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_26.p(), unused__.p());
                                                            t_26.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_27.p(), unused__.p());
                                                            t_27.live()
                                                        },
                                                    );
                                                    t_22.live()
                                                });
                                                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_21.live(), c"r3.replacement()".as_ptr(), &r3.replacement());
                                            }
                                            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_28, Message);
                                                    rt::temp!(t_30, AssertHelper);
                                                    Message::ctor(t_28.p());
                                                    let a_29 = t_28.live() as *const Message;
                                                    AssertHelper::ctor(t_30.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1045, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_30.live(), a_29);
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

pub static RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsSameType_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsSameType_Test_test_info_()
{
    *RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsSameType_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e0a8);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpeculativeNumberLessThanOrEqualWithCheckBoundsSameType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1015,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1015,
            ),
            unique_ptr_e0a8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsSameType_Test,
                    >,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsSameType_Test,
                >::internal_new_4a7aa());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_SpeculativeNumberLessThanOrEqualWithCheckBoundsSameType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// SpeculativeNumberAdd

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsBetterType_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsBetterType_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsBetterType_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsBetterType_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsBetterType_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsBetterType_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsBetterType_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsBetterType_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsBetterType_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsBetterType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsBetterType_Test_vtable {
        destroy: RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsBetterType_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsBetterType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsBetterType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsBetterType_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsBetterType_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // SpeculativeNumberAdd
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, Typer);
        Typer::ctor(
            typer,
            GraphTest::broker(this as *mut GraphTest),
            Flags::<u8, u8>::base_new_T_a7beb(Typer::kNoFlags),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
        );
        let _typer = rt::guard(typer);
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback_done = false;
            while !feedback_done {
                {
                    rt::local!(gtest_trace_1056, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_1056,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            1056,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<9>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback".as_ptr() as *const [i8; 9],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback,
                            ),
                        );
                    }
                    let _gtest_trace_1056 = rt::guard(gtest_trace_1056);
                    while !feedback_done {
                        for hint in rt::values_in(kNumberOperationHints.p()) {
                            let mut hint_done = false;
                            while !hint_done {
                                {
                                    rt::local!(gtest_trace_1057, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_1057,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            1057,
                                            Message::op_shl_NumberOperationHint(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<5>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"hint".as_ptr() as *const [i8; 5],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                hint,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_1057 = rt::guard(gtest_trace_1057);
                                    while !hint_done {
                                        let lhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
                                        let rhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 1);
                                        let length =
                                            GraphTest::Parameter_Type(this as *mut GraphTest, Type::Unsigned31(), 2);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckBounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback,
                                                Flags::<u8, u8>::base_new_c7c33(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 1067, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1068, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::SpeculativeNumberAdd(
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
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            add2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 1073, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            {
                                                rt::temp!(t_16, Matcher_NumberOperationHint);
                                                rt::temp!(t_17, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_18, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_19, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_20, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_15, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_14, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                                                    IsSpeculativeNumberAdd(
                                                        t_15.p(),
                                                        {
                                                            Matcher_NumberOperationHint::ctor(t_16.p(), hint);
                                                            t_16.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_17.p(),
                                                                check1,
                                                            );
                                                            t_17.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_18.p(),
                                                                rhs,
                                                            );
                                                            t_18.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_19.p(), unused__.p());
                                                            t_19.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_20.p(), unused__.p());
                                                            t_20.live()
                                                        },
                                                    );
                                                    t_15.live()
                                                });
                                                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"r2.replacement()".as_ptr(), &r2.replacement());
                                            }
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_21, Message);
                                                    rt::temp!(t_23, AssertHelper);
                                                    Message::ctor(t_21.p());
                                                    let a_22 = t_21.live() as *const Message;
                                                    AssertHelper::ctor(t_23.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1075, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_23.live(), a_22);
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

pub static RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsBetterType_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsBetterType_Test_test_info_() {
    *RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsBetterType_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_cf93_2cf93);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpeculativeNumberAddWithCheckBoundsBetterType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1054,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1054,
            ),
            __Cr_unique_ptr_cf93_2cf93::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsBetterType_Test>,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsBetterType_Test,
                >::internal_new_213f0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsBetterType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsSameType_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsSameType_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsSameType_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsSameType_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsSameType_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsSameType_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsSameType_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsSameType_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsSameType_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsSameType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsSameType_Test_vtable {
        destroy: RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsSameType_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsSameType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsSameType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsSameType_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsSameType_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, Typer);
        Typer::ctor(
            typer,
            GraphTest::broker(this as *mut GraphTest),
            Flags::<u8, u8>::base_new_T_a7beb(Typer::kNoFlags),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
        );
        let _typer = rt::guard(typer);
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback_done = false;
            while !feedback_done {
                {
                    rt::local!(gtest_trace_1082, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_1082,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            1082,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<9>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback".as_ptr() as *const [i8; 9],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback,
                            ),
                        );
                    }
                    let _gtest_trace_1082 = rt::guard(gtest_trace_1082);
                    while !feedback_done {
                        for hint in rt::values_in(kNumberOperationHints.p()) {
                            let mut hint_done = false;
                            while !hint_done {
                                {
                                    rt::local!(gtest_trace_1083, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_1083,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            1083,
                                            Message::op_shl_NumberOperationHint(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<5>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"hint".as_ptr() as *const [i8; 5],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                hint,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_1083 = rt::guard(gtest_trace_1083);
                                    while !hint_done {
                                        let lhs = GraphTest::Parameter_Type(
                                            this as *mut GraphTest,
                                            Type::Range_f64(
                                                42.0,
                                                42.0,
                                                WithZoneMixin::<TestWithNativeContext>::zone(
                                                    this as *mut WithZoneMixin<TestWithNativeContext>,
                                                ),
                                            ),
                                            0,
                                        );
                                        let rhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
                                        let length =
                                            GraphTest::Parameter_Type(this as *mut GraphTest, Type::Unsigned31(), 1);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckBounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback,
                                                Flags::<u8, u8>::base_new_c7c33(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 1093, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1094, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::SpeculativeNumberAdd(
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
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            add2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 1099, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            {
                                                rt::temp!(t_16, Matcher_NumberOperationHint);
                                                rt::temp!(t_17, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_18, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_19, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_20, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_15, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_14, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                                                    IsSpeculativeNumberAdd(
                                                        t_15.p(),
                                                        {
                                                            Matcher_NumberOperationHint::ctor(t_16.p(), hint);
                                                            t_16.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_17.p(),
                                                                lhs,
                                                            );
                                                            t_17.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_18.p(),
                                                                rhs,
                                                            );
                                                            t_18.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_19.p(), unused__.p());
                                                            t_19.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_20.p(), unused__.p());
                                                            t_20.live()
                                                        },
                                                    );
                                                    t_15.live()
                                                });
                                                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"r2.replacement()".as_ptr(), &r2.replacement());
                                            }
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_21, Message);
                                                    rt::temp!(t_23, AssertHelper);
                                                    Message::ctor(t_21.p());
                                                    let a_22 = t_21.live() as *const Message;
                                                    AssertHelper::ctor(t_23.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1101, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_23.live(), a_22);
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

pub static RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsSameType_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsSameType_Test_test_info_() {
    *RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsSameType_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b6c3);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpeculativeNumberAddWithCheckBoundsSameType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1080,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1080,
            ),
            unique_ptr_b6c3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsSameType_Test>,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsSameType_Test,
                >::internal_new_fbed8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_SpeculativeNumberAddWithCheckBoundsSameType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// SpeculativeNumberSubtract

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsBetterType_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsBetterType_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsBetterType_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsBetterType_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsBetterType_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsBetterType_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsBetterType_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsBetterType_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsBetterType_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsBetterType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsBetterType_Test_vtable {
        destroy: RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsBetterType_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsBetterType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsBetterType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsBetterType_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsBetterType_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // SpeculativeNumberSubtract
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, Typer);
        Typer::ctor(
            typer,
            GraphTest::broker(this as *mut GraphTest),
            Flags::<u8, u8>::base_new_T_a7beb(Typer::kNoFlags),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
        );
        let _typer = rt::guard(typer);
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback_done = false;
            while !feedback_done {
                {
                    rt::local!(gtest_trace_1112, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_1112,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            1112,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<9>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback".as_ptr() as *const [i8; 9],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback,
                            ),
                        );
                    }
                    let _gtest_trace_1112 = rt::guard(gtest_trace_1112);
                    while !feedback_done {
                        for hint in rt::values_in(kNumberOperationHints.p()) {
                            let mut hint_done = false;
                            while !hint_done {
                                {
                                    rt::local!(gtest_trace_1113, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_1113,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            1113,
                                            Message::op_shl_NumberOperationHint(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<5>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"hint".as_ptr() as *const [i8; 5],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                hint,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_1113 = rt::guard(gtest_trace_1113);
                                    while !hint_done {
                                        let lhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
                                        let rhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 1);
                                        let length =
                                            GraphTest::Parameter_Type(this as *mut GraphTest, Type::Unsigned31(), 2);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckBounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback,
                                                Flags::<u8, u8>::base_new_c7c33(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 1123, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1124, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::SpeculativeNumberSubtract(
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
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            subtract2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 1130, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            {
                                                rt::temp!(t_16, Matcher_NumberOperationHint);
                                                rt::temp!(t_17, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_18, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_19, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_20, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_15, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_14, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                                                    IsSpeculativeNumberSubtract(
                                                        t_15.p(),
                                                        {
                                                            Matcher_NumberOperationHint::ctor(t_16.p(), hint);
                                                            t_16.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_17.p(),
                                                                check1,
                                                            );
                                                            t_17.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_18.p(),
                                                                rhs,
                                                            );
                                                            t_18.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_19.p(), unused__.p());
                                                            t_19.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_20.p(), unused__.p());
                                                            t_20.live()
                                                        },
                                                    );
                                                    t_15.live()
                                                });
                                                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"r2.replacement()".as_ptr(), &r2.replacement());
                                            }
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_21, Message);
                                                    rt::temp!(t_23, AssertHelper);
                                                    Message::ctor(t_21.p());
                                                    let a_22 = t_21.live() as *const Message;
                                                    AssertHelper::ctor(t_23.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1132, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_23.live(), a_22);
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

pub static RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsBetterType_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsBetterType_Test_test_info_() {
    *RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsBetterType_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_93fa);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpeculativeNumberSubtractWithCheckBoundsBetterType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1110,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1110,
            ),
            unique_ptr_93fa::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsBetterType_Test>,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsBetterType_Test,
                >::internal_new_888a1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsBetterType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsSameType_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsSameType_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsSameType_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsSameType_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsSameType_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsSameType_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsSameType_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsSameType_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsSameType_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsSameType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsSameType_Test_vtable {
        destroy: RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsSameType_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsSameType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsSameType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsSameType_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsSameType_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, Typer);
        Typer::ctor(
            typer,
            GraphTest::broker(this as *mut GraphTest),
            Flags::<u8, u8>::base_new_T_a7beb(Typer::kNoFlags),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
        );
        let _typer = rt::guard(typer);
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback_done = false;
            while !feedback_done {
                {
                    rt::local!(gtest_trace_1140, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_1140,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            1140,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<9>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback".as_ptr() as *const [i8; 9],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback,
                            ),
                        );
                    }
                    let _gtest_trace_1140 = rt::guard(gtest_trace_1140);
                    while !feedback_done {
                        for hint in rt::values_in(kNumberOperationHints.p()) {
                            let mut hint_done = false;
                            while !hint_done {
                                {
                                    rt::local!(gtest_trace_1141, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_1141,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            1141,
                                            Message::op_shl_NumberOperationHint(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<5>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"hint".as_ptr() as *const [i8; 5],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                hint,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_1141 = rt::guard(gtest_trace_1141);
                                    while !hint_done {
                                        let lhs = GraphTest::Parameter_Type(
                                            this as *mut GraphTest,
                                            Type::Range_f64(
                                                42.0,
                                                42.0,
                                                WithZoneMixin::<TestWithNativeContext>::zone(
                                                    this as *mut WithZoneMixin<TestWithNativeContext>,
                                                ),
                                            ),
                                            0,
                                        );
                                        let rhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
                                        let length =
                                            GraphTest::Parameter_Type(this as *mut GraphTest, Type::Unsigned31(), 1);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckBounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback,
                                                Flags::<u8, u8>::base_new_c7c33(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 1151, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1152, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::SpeculativeNumberSubtract(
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
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            subtract2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 1158, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            {
                                                rt::temp!(t_16, Matcher_NumberOperationHint);
                                                rt::temp!(t_17, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_18, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_19, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_20, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_15, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_14, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                                                    IsSpeculativeNumberSubtract(
                                                        t_15.p(),
                                                        {
                                                            Matcher_NumberOperationHint::ctor(t_16.p(), hint);
                                                            t_16.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_17.p(),
                                                                lhs,
                                                            );
                                                            t_17.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_18.p(),
                                                                rhs,
                                                            );
                                                            t_18.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_19.p(), unused__.p());
                                                            t_19.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_20.p(), unused__.p());
                                                            t_20.live()
                                                        },
                                                    );
                                                    t_15.live()
                                                });
                                                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"r2.replacement()".as_ptr(), &r2.replacement());
                                            }
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_21, Message);
                                                    rt::temp!(t_23, AssertHelper);
                                                    Message::ctor(t_21.p());
                                                    let a_22 = t_21.live() as *const Message;
                                                    AssertHelper::ctor(t_23.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1160, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_23.live(), a_22);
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

pub static RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsSameType_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsSameType_Test_test_info_() {
    *RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsSameType_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6b23);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpeculativeNumberSubtractWithCheckBoundsSameType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1138,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1138,
            ),
            unique_ptr_6b23::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsSameType_Test>,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsSameType_Test,
                >::internal_new_037ea());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_SpeculativeNumberSubtractWithCheckBoundsSameType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// SpeculativeSmallIntegerAdd

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsBetterType_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsBetterType_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsBetterType_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsBetterType_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsBetterType_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsBetterType_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsBetterType_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsBetterType_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsBetterType_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsBetterType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsBetterType_Test_vtable {
        destroy: RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsBetterType_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsBetterType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsBetterType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsBetterType_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsBetterType_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // SpeculativeSmallIntegerAdd
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, Typer);
        Typer::ctor(
            typer,
            GraphTest::broker(this as *mut GraphTest),
            Flags::<u8, u8>::base_new_T_a7beb(Typer::kNoFlags),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
        );
        let _typer = rt::guard(typer);
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback_done = false;
            while !feedback_done {
                {
                    rt::local!(gtest_trace_1171, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_1171,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            1171,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<9>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback".as_ptr() as *const [i8; 9],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback,
                            ),
                        );
                    }
                    let _gtest_trace_1171 = rt::guard(gtest_trace_1171);
                    while !feedback_done {
                        for hint in rt::values_in(kNumberOperationHints.p()) {
                            let mut hint_done = false;
                            while !hint_done {
                                {
                                    rt::local!(gtest_trace_1172, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_1172,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            1172,
                                            Message::op_shl_NumberOperationHint(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<5>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"hint".as_ptr() as *const [i8; 5],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                hint,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_1172 = rt::guard(gtest_trace_1172);
                                    while !hint_done {
                                        let lhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
                                        let rhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 1);
                                        let length =
                                            GraphTest::Parameter_Type(this as *mut GraphTest, Type::Unsigned31(), 2);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckBounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback,
                                                Flags::<u8, u8>::base_new_c7c33(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 1182, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1183, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::SpeculativeSmallIntegerAdd(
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
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            add2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 1189, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            {
                                                rt::temp!(t_16, Matcher_NumberOperationHint);
                                                rt::temp!(t_17, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_18, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_19, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_20, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_15, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_14, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                                                    IsSpeculativeSmallIntegerAdd(
                                                        t_15.p(),
                                                        {
                                                            Matcher_NumberOperationHint::ctor(t_16.p(), hint);
                                                            t_16.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_17.p(),
                                                                check1,
                                                            );
                                                            t_17.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_18.p(),
                                                                rhs,
                                                            );
                                                            t_18.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_19.p(), unused__.p());
                                                            t_19.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_20.p(), unused__.p());
                                                            t_20.live()
                                                        },
                                                    );
                                                    t_15.live()
                                                });
                                                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"r2.replacement()".as_ptr(), &r2.replacement());
                                            }
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_21, Message);
                                                    rt::temp!(t_23, AssertHelper);
                                                    Message::ctor(t_21.p());
                                                    let a_22 = t_21.live() as *const Message;
                                                    AssertHelper::ctor(t_23.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1191, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_23.live(), a_22);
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

pub static RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsBetterType_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsBetterType_Test_test_info_() {
    *RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsBetterType_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dd3a);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpeculativeSmallIntegerAddWithCheckBoundsBetterType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1169,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1169,
            ),
            unique_ptr_dd3a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsBetterType_Test>,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsBetterType_Test,
                >::internal_new_458fa());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsBetterType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsSameType_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsSameType_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsSameType_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsSameType_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsSameType_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsSameType_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsSameType_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsSameType_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsSameType_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsSameType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsSameType_Test_vtable {
        destroy: RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsSameType_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsSameType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsSameType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsSameType_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsSameType_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, Typer);
        Typer::ctor(
            typer,
            GraphTest::broker(this as *mut GraphTest),
            Flags::<u8, u8>::base_new_T_a7beb(Typer::kNoFlags),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
        );
        let _typer = rt::guard(typer);
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback_done = false;
            while !feedback_done {
                {
                    rt::local!(gtest_trace_1199, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_1199,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            1199,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<9>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback".as_ptr() as *const [i8; 9],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback,
                            ),
                        );
                    }
                    let _gtest_trace_1199 = rt::guard(gtest_trace_1199);
                    while !feedback_done {
                        for hint in rt::values_in(kNumberOperationHints.p()) {
                            let mut hint_done = false;
                            while !hint_done {
                                {
                                    rt::local!(gtest_trace_1200, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_1200,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            1200,
                                            Message::op_shl_NumberOperationHint(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<5>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"hint".as_ptr() as *const [i8; 5],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                hint,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_1200 = rt::guard(gtest_trace_1200);
                                    while !hint_done {
                                        let lhs = GraphTest::Parameter_Type(
                                            this as *mut GraphTest,
                                            Type::Range_f64(
                                                42.0,
                                                42.0,
                                                WithZoneMixin::<TestWithNativeContext>::zone(
                                                    this as *mut WithZoneMixin<TestWithNativeContext>,
                                                ),
                                            ),
                                            0,
                                        );
                                        let rhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
                                        let length =
                                            GraphTest::Parameter_Type(this as *mut GraphTest, Type::Unsigned31(), 1);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckBounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback,
                                                Flags::<u8, u8>::base_new_c7c33(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 1210, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1211, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::SpeculativeSmallIntegerAdd(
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
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            add2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 1217, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            {
                                                rt::temp!(t_16, Matcher_NumberOperationHint);
                                                rt::temp!(t_17, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_18, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_19, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_20, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_15, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_14, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                                                    IsSpeculativeSmallIntegerAdd(
                                                        t_15.p(),
                                                        {
                                                            Matcher_NumberOperationHint::ctor(t_16.p(), hint);
                                                            t_16.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_17.p(),
                                                                lhs,
                                                            );
                                                            t_17.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_18.p(),
                                                                rhs,
                                                            );
                                                            t_18.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_19.p(), unused__.p());
                                                            t_19.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_20.p(), unused__.p());
                                                            t_20.live()
                                                        },
                                                    );
                                                    t_15.live()
                                                });
                                                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"r2.replacement()".as_ptr(), &r2.replacement());
                                            }
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_21, Message);
                                                    rt::temp!(t_23, AssertHelper);
                                                    Message::ctor(t_21.p());
                                                    let a_22 = t_21.live() as *const Message;
                                                    AssertHelper::ctor(t_23.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1219, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_23.live(), a_22);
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

pub static RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsSameType_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsSameType_Test_test_info_() {
    *RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsSameType_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0001);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpeculativeSmallIntegerAddWithCheckBoundsSameType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1197,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1197,
            ),
            unique_ptr_0001::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsSameType_Test>,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsSameType_Test,
                >::internal_new_7a690());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_SpeculativeSmallIntegerAddWithCheckBoundsSameType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// SpeculativeSmallIntegerSubtract

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsBetterType_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsBetterType_Test_vtable {
    pub destroy:
        unsafe fn(*mut RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsBetterType_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsBetterType_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsBetterType_Test),
    pub TearDown:
        unsafe fn(*mut RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsBetterType_Test),
    pub TestBody:
        unsafe fn(*mut RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsBetterType_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsBetterType_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsBetterType_Test_VTABLE: rt::Const<
    (rt::VTable<RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsBetterType_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsBetterType_Test_vtable {
        destroy: RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsBetterType_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsBetterType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsBetterType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsBetterType_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsBetterType_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // SpeculativeSmallIntegerSubtract
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, Typer);
        Typer::ctor(
            typer,
            GraphTest::broker(this as *mut GraphTest),
            Flags::<u8, u8>::base_new_T_a7beb(Typer::kNoFlags),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
        );
        let _typer = rt::guard(typer);
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback_done = false;
            while !feedback_done {
                {
                    rt::local!(gtest_trace_1230, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_1230,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            1230,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<9>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback".as_ptr() as *const [i8; 9],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback,
                            ),
                        );
                    }
                    let _gtest_trace_1230 = rt::guard(gtest_trace_1230);
                    while !feedback_done {
                        for hint in rt::values_in(kNumberOperationHints.p()) {
                            let mut hint_done = false;
                            while !hint_done {
                                {
                                    rt::local!(gtest_trace_1231, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_1231,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            1231,
                                            Message::op_shl_NumberOperationHint(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<5>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"hint".as_ptr() as *const [i8; 5],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                hint,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_1231 = rt::guard(gtest_trace_1231);
                                    while !hint_done {
                                        let lhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
                                        let rhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 1);
                                        let length =
                                            GraphTest::Parameter_Type(this as *mut GraphTest, Type::Unsigned31(), 2);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckBounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback,
                                                Flags::<u8, u8>::base_new_c7c33(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 1241, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1242, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::SpeculativeSmallIntegerSubtract(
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
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            subtract2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 1248, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            {
                                                rt::temp!(t_16, Matcher_NumberOperationHint);
                                                rt::temp!(t_17, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_18, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_19, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_20, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_15, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_14, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                                                    IsSpeculativeSmallIntegerSubtract(
                                                        t_15.p(),
                                                        {
                                                            Matcher_NumberOperationHint::ctor(t_16.p(), hint);
                                                            t_16.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_17.p(),
                                                                check1,
                                                            );
                                                            t_17.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_18.p(),
                                                                rhs,
                                                            );
                                                            t_18.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_19.p(), unused__.p());
                                                            t_19.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_20.p(), unused__.p());
                                                            t_20.live()
                                                        },
                                                    );
                                                    t_15.live()
                                                });
                                                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"r2.replacement()".as_ptr(), &r2.replacement());
                                            }
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_21, Message);
                                                    rt::temp!(t_23, AssertHelper);
                                                    Message::ctor(t_21.p());
                                                    let a_22 = t_21.live() as *const Message;
                                                    AssertHelper::ctor(t_23.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1250, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_23.live(), a_22);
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

pub static RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsBetterType_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsBetterType_Test_test_info_()
{
    *RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsBetterType_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_df1e);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpeculativeSmallIntegerSubtractWithCheckBoundsBetterType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1228,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1228,
            ),
            unique_ptr_df1e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsBetterType_Test,
                    >,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsBetterType_Test,
                >::internal_new_dc986());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsBetterType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsSameType_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsSameType_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsSameType_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsSameType_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsSameType_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsSameType_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsSameType_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsSameType_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsSameType_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsSameType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsSameType_Test_vtable {
        destroy: RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsSameType_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsSameType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsSameType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsSameType_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsSameType_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, Typer);
        Typer::ctor(
            typer,
            GraphTest::broker(this as *mut GraphTest),
            Flags::<u8, u8>::base_new_T_a7beb(Typer::kNoFlags),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
        );
        let _typer = rt::guard(typer);
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback_done = false;
            while !feedback_done {
                {
                    rt::local!(gtest_trace_1258, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_1258,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            1258,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<9>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback".as_ptr() as *const [i8; 9],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback,
                            ),
                        );
                    }
                    let _gtest_trace_1258 = rt::guard(gtest_trace_1258);
                    while !feedback_done {
                        for hint in rt::values_in(kNumberOperationHints.p()) {
                            let mut hint_done = false;
                            while !hint_done {
                                {
                                    rt::local!(gtest_trace_1259, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_1259,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            1259,
                                            Message::op_shl_NumberOperationHint(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<5>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"hint".as_ptr() as *const [i8; 5],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                hint,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_1259 = rt::guard(gtest_trace_1259);
                                    while !hint_done {
                                        let lhs = GraphTest::Parameter_Type(
                                            this as *mut GraphTest,
                                            Type::Range_f64(
                                                42.0,
                                                42.0,
                                                WithZoneMixin::<TestWithNativeContext>::zone(
                                                    this as *mut WithZoneMixin<TestWithNativeContext>,
                                                ),
                                            ),
                                            0,
                                        );
                                        let rhs = GraphTest::Parameter_Type(this as *mut GraphTest, Type::Any(), 0);
                                        let length =
                                            GraphTest::Parameter_Type(this as *mut GraphTest, Type::Unsigned31(), 1);
                                        let mut effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::CheckBounds(
                                                RedundancyEliminationTest::simplified(
                                                    this as *mut RedundancyEliminationTest,
                                                ),
                                                &raw const feedback,
                                                Flags::<u8, u8>::base_new_c7c33(),
                                            ),
                                            lhs,
                                            length,
                                            effect,
                                            control,
                                        );
                                        let check1 = effect;
                                        let r1 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            check1,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_3, Message);
                                                    rt::temp!(t_6, string);
                                                    rt::temp!(t_5, AssertHelper);
                                                    Message::ctor(t_3.p());
                                                    let a_4 = t_3.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 1269, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_6.live()
                                                    }));
                                                    AssertHelper::op_assign(t_5.live(), a_4);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"r1.replacement()".as_ptr(),
                                                c"check1".as_ptr(),
                                                &r1.replacement(),
                                                &raw const check1,
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1270, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
                                                }
                                            }
                                        }
                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                            GraphTest::graph(this as *mut GraphTest),
                                            SimplifiedOperatorBuilder::SpeculativeSmallIntegerSubtract(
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
                                        let r2 = RedundancyEliminationTest::Reduce(
                                            this as *mut RedundancyEliminationTest,
                                            subtract2,
                                        );
                                        {
                                            let mut gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                                expected_result: true,
                                            };
                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                {
                                                    rt::temp!(t_10, Message);
                                                    rt::temp!(t_13, string);
                                                    rt::temp!(t_12, AssertHelper);
                                                    Message::ctor(t_10.p());
                                                    let a_11 = t_10.live() as *const Message;
                                                    AssertHelper::ctor_string_view(t_12.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 1276, string::to_string_view({
                                                        GetBoolAssertionFailureMessage(t_13.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                        t_13.live()
                                                    }));
                                                    AssertHelper::op_assign(t_12.live(), a_11);
                                                }
                                                return;
                                            }
                                        }
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            {
                                                rt::temp!(t_16, Matcher_NumberOperationHint);
                                                rt::temp!(t_17, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_18, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_19, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_20, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_15, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_14, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                                                    IsSpeculativeSmallIntegerSubtract(
                                                        t_15.p(),
                                                        {
                                                            Matcher_NumberOperationHint::ctor(t_16.p(), hint);
                                                            t_16.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_17.p(),
                                                                lhs,
                                                            );
                                                            t_17.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(
                                                                t_18.p(),
                                                                rhs,
                                                            );
                                                            t_18.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_19.p(), unused__.p());
                                                            t_19.live()
                                                        },
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_20.p(), unused__.p());
                                                            t_20.live()
                                                        },
                                                    );
                                                    t_15.live()
                                                });
                                                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"r2.replacement()".as_ptr(), &r2.replacement());
                                            }
                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_21, Message);
                                                    rt::temp!(t_23, AssertHelper);
                                                    Message::ctor(t_21.p());
                                                    let a_22 = t_21.live() as *const Message;
                                                    AssertHelper::ctor(t_23.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1278, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_23.live(), a_22);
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

pub static RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsSameType_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsSameType_Test_test_info_() {
    *RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsSameType_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9793);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpeculativeSmallIntegerSubtractWithCheckBoundsSameType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1256,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1256,
            ),
            unique_ptr_9793::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsSameType_Test,
                    >,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsSameType_Test,
                >::internal_new_88477());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_SpeculativeSmallIntegerSubtractWithCheckBoundsSameType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

// -----------------------------------------------------------------------------
// SpeculativeToNumber

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsBetterType_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsBetterType_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsBetterType_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsBetterType_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsBetterType_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsBetterType_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsBetterType_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsBetterType_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsBetterType_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsBetterType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsBetterType_Test_vtable {
        destroy: RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsBetterType_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsBetterType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsBetterType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsBetterType_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsBetterType_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // SpeculativeToNumber
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, Typer);
        Typer::ctor(
            typer,
            GraphTest::broker(this as *mut GraphTest),
            Flags::<u8, u8>::base_new_T_a7beb(Typer::kNoFlags),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
        );
        let _typer = rt::guard(typer);
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_1289, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_1289,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            1289,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_1289 = rt::guard(gtest_trace_1289);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_1290, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_1290,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            1290,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_1290 = rt::guard(gtest_trace_1290);
                                    while !feedback2_done {
                                        for hint in rt::values_in(kNumberOperationHints.p()) {
                                            let mut hint_done = false;
                                            while !hint_done {
                                                {
                                                    rt::local!(gtest_trace_1291, ScopedTrace);
                                                    {
                                                        rt::temp!(t_3, Message);
                                                        ScopedTrace::ctor_Message(gtest_trace_1291, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1291, Message::op_shl_NumberOperationHint(Message::op_shl_i8_array_ref::<4>(Message::op_shl_i8_array_ref::<5>({
                                                            Message::ctor(t_3.p());
                                                            t_3.live()
                                                        }, c"hint".as_ptr() as *const [i8; 5]), c" = ".as_ptr() as *const [i8; 4]), hint));
                                                    }
                                                    let _gtest_trace_1291 = rt::guard(gtest_trace_1291);
                                                    while !hint_done {
                                                        let index = GraphTest::Parameter_Type(
                                                            this as *mut GraphTest,
                                                            Type::Any(),
                                                            0,
                                                        );
                                                        let length = GraphTest::Parameter_Type(
                                                            this as *mut GraphTest,
                                                            Type::Unsigned31(),
                                                            1,
                                                        );
                                                        let mut effect =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        let control =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::CheckBounds(
                                                                RedundancyEliminationTest::simplified(
                                                                    this as *mut RedundancyEliminationTest,
                                                                ),
                                                                &raw const feedback1,
                                                                Flags::<u8, u8>::base_new_c7c33(),
                                                            ),
                                                            index,
                                                            length,
                                                            effect,
                                                            control,
                                                        );
                                                        let check1 = effect;
                                                        let r1 = RedundancyEliminationTest::Reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check1,
                                                        );
                                                        {
                                                            let mut gtest_are_ = AssertionResultExpectation {
                                                                assertion_result: AssertionResult::new_bool_0(
                                                                    r1.Changed(),
                                                                ),
                                                                expected_result: true,
                                                            };
                                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t_4, Message);
                                                                    rt::temp!(t_7, string);
                                                                    rt::temp!(t_6, AssertHelper);
                                                                    Message::ctor(t_4.p());
                                                                    let a_5 = t_4.live() as *const Message;
                                                                    AssertHelper::ctor_string_view(t_6.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 1301, string::to_string_view({
                                                                        GetBoolAssertionFailureMessage(t_7.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                                        t_7.live()
                                                                    }));
                                                                    AssertHelper::op_assign(t_6.live(), a_5);
                                                                }
                                                                return;
                                                            }
                                                        }
                                                        {
                                                            let mut gtest_ar = rt::room!(AssertionResult);
                                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<
                                                                Node,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                c"r1.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r1.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t_8, Message);
                                                                    rt::temp!(t_10, AssertHelper);
                                                                    Message::ctor(t_8.p());
                                                                    let a_9 = t_8.live() as *const Message;
                                                                    AssertHelper::ctor(t_10.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1302, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::op_assign(t_10.live(), a_9);
                                                                }
                                                            }
                                                        }
                                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::SpeculativeToNumber(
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
                                                        let r2 = RedundancyEliminationTest::Reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            to_number2,
                                                        );
                                                        {
                                                            let mut gtest_are_ = AssertionResultExpectation {
                                                                assertion_result: AssertionResult::new_bool_0(
                                                                    r2.Changed(),
                                                                ),
                                                                expected_result: true,
                                                            };
                                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t_11, Message);
                                                                    rt::temp!(t_14, string);
                                                                    rt::temp!(t_13, AssertHelper);
                                                                    Message::ctor(t_11.p());
                                                                    let a_12 = t_11.live() as *const Message;
                                                                    AssertHelper::ctor_string_view(t_13.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 1308, string::to_string_view({
                                                                        GetBoolAssertionFailureMessage(t_14.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                                        t_14.live()
                                                                    }));
                                                                    AssertHelper::op_assign(t_13.live(), a_12);
                                                                }
                                                                return;
                                                            }
                                                        }
                                                        {
                                                            let mut gtest_ar = rt::room!(AssertionResult);
                                                            {
                                                                rt::temp!(t_17, Matcher<*mut Node, *mut Node>);
                                                                rt::temp!(t_16, Matcher<*mut Node, *mut Node>);
                                                                rt::temp!(
                                                                    t_15,
                                                                    PredicateFormatterFromMatcher_Matcher_Node_ptr
                                                                );
                                                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(
                                                                    t_15.p(),
                                                                    {
                                                                        IsSpeculativeToNumber(t_16.p(), {
                                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_17.p(), check1);
                                                                            t_17.live()
                                                                        });
                                                                        t_16.live()
                                                                    },
                                                                );
                                                                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_15.live(), c"r2.replacement()".as_ptr(), &r2.replacement());
                                                            }
                                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t_18, Message);
                                                                    rt::temp!(t_20, AssertHelper);
                                                                    Message::ctor(t_18.p());
                                                                    let a_19 = t_18.live() as *const Message;
                                                                    AssertHelper::ctor(t_20.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1309, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::op_assign(t_20.live(), a_19);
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

pub static RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsBetterType_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsBetterType_Test_test_info_() {
    *RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsBetterType_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e675);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpeculativeToNumberWithCheckBoundsBetterType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1287,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1287,
            ),
            unique_ptr_e675::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsBetterType_Test>,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsBetterType_Test,
                >::internal_new_98cd9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsBetterType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsSameType_Test {
    pub base: RedundancyEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsSameType_Test_vtable {
    pub destroy: unsafe fn(*mut RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsSameType_Test),
    pub delete: unsafe fn(*mut RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsSameType_Test),
    pub SetUp: unsafe fn(*mut RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsSameType_Test),
    pub TearDown: unsafe fn(*mut RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsSameType_Test),
    pub TestBody: unsafe fn(*mut RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsSameType_Test),
    pub Setup: unsafe fn(
        *mut RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsSameType_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsSameType_Test_VTABLE: rt::Const<(
    rt::VTable<RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsSameType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsSameType_Test_vtable {
        destroy: RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsSameType_Test::dtor,
        delete: |p0| unsafe {
            RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsSameType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsSameType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsSameType_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RedundancyEliminationTest::ctor(this as *mut RedundancyEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsSameType_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(typer, Typer);
        Typer::ctor(
            typer,
            GraphTest::broker(this as *mut GraphTest),
            Flags::<u8, u8>::base_new_T_a7beb(Typer::kNoFlags),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
        );
        let _typer = rt::guard(typer);
        let range_1 = RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
        for feedback1 in
            rt::values(vector_FeedbackSource::begin_const(range_1).__i_, vector_FeedbackSource::end_const(range_1).__i_)
        {
            let mut feedback1_done = false;
            while !feedback1_done {
                {
                    rt::local!(gtest_trace_1317, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_1317,
                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                            1317,
                            Message::op_shl_FeedbackSource(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<10>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"feedback1".as_ptr() as *const [i8; 10],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const feedback1,
                            ),
                        );
                    }
                    let _gtest_trace_1317 = rt::guard(gtest_trace_1317);
                    while !feedback1_done {
                        let range_2 =
                            RedundancyEliminationTest::vector_slot_pairs(this as *const RedundancyEliminationTest);
                        for feedback2 in rt::values(
                            vector_FeedbackSource::begin_const(range_2).__i_,
                            vector_FeedbackSource::end_const(range_2).__i_,
                        ) {
                            let mut feedback2_done = false;
                            while !feedback2_done {
                                {
                                    rt::local!(gtest_trace_1318, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_1318,
                                            c"../../test/unittests/compiler/redundancy-elimination-unittest.cc"
                                                .as_ptr(),
                                            1318,
                                            Message::op_shl_FeedbackSource(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<10>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"feedback2".as_ptr() as *const [i8; 10],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const feedback2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_1318 = rt::guard(gtest_trace_1318);
                                    while !feedback2_done {
                                        for hint in rt::values_in(kNumberOperationHints.p()) {
                                            let mut hint_done = false;
                                            while !hint_done {
                                                {
                                                    rt::local!(gtest_trace_1319, ScopedTrace);
                                                    {
                                                        rt::temp!(t_3, Message);
                                                        ScopedTrace::ctor_Message(gtest_trace_1319, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1319, Message::op_shl_NumberOperationHint(Message::op_shl_i8_array_ref::<4>(Message::op_shl_i8_array_ref::<5>({
                                                            Message::ctor(t_3.p());
                                                            t_3.live()
                                                        }, c"hint".as_ptr() as *const [i8; 5]), c" = ".as_ptr() as *const [i8; 4]), hint));
                                                    }
                                                    let _gtest_trace_1319 = rt::guard(gtest_trace_1319);
                                                    while !hint_done {
                                                        let index = GraphTest::Parameter_Type(
                                                            this as *mut GraphTest,
                                                            Type::Range_f64(
                                                                42.0,
                                                                42.0,
                                                                WithZoneMixin::<TestWithNativeContext>::zone(
                                                                    this as *mut WithZoneMixin<TestWithNativeContext>,
                                                                ),
                                                            ),
                                                            0,
                                                        );
                                                        let length = GraphTest::Parameter_Type(
                                                            this as *mut GraphTest,
                                                            Type::Unsigned31(),
                                                            1,
                                                        );
                                                        let mut effect =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        let control =
                                                            TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                        effect = TFGraph::NewNode_Node_ptr_7d0a(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::CheckBounds(
                                                                RedundancyEliminationTest::simplified(
                                                                    this as *mut RedundancyEliminationTest,
                                                                ),
                                                                &raw const feedback1,
                                                                Flags::<u8, u8>::base_new_c7c33(),
                                                            ),
                                                            index,
                                                            length,
                                                            effect,
                                                            control,
                                                        );
                                                        let check1 = effect;
                                                        let r1 = RedundancyEliminationTest::Reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            check1,
                                                        );
                                                        {
                                                            let mut gtest_are_ = AssertionResultExpectation {
                                                                assertion_result: AssertionResult::new_bool_0(
                                                                    r1.Changed(),
                                                                ),
                                                                expected_result: true,
                                                            };
                                                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t_4, Message);
                                                                    rt::temp!(t_7, string);
                                                                    rt::temp!(t_6, AssertHelper);
                                                                    Message::ctor(t_4.p());
                                                                    let a_5 = t_4.live() as *const Message;
                                                                    AssertHelper::ctor_string_view(t_6.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 1329, string::to_string_view({
                                                                        GetBoolAssertionFailureMessage(t_7.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                                        t_7.live()
                                                                    }));
                                                                    AssertHelper::op_assign(t_6.live(), a_5);
                                                                }
                                                                return;
                                                            }
                                                        }
                                                        {
                                                            let mut gtest_ar = rt::room!(AssertionResult);
                                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<
                                                                Node,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                c"r1.replacement()".as_ptr(),
                                                                c"check1".as_ptr(),
                                                                &r1.replacement(),
                                                                &raw const check1,
                                                            );
                                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t_8, Message);
                                                                    rt::temp!(t_10, AssertHelper);
                                                                    Message::ctor(t_8.p());
                                                                    let a_9 = t_8.live() as *const Message;
                                                                    AssertHelper::ctor(t_10.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1330, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::op_assign(t_10.live(), a_9);
                                                                }
                                                            }
                                                        }
                                                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                                            GraphTest::graph(this as *mut GraphTest),
                                                            SimplifiedOperatorBuilder::SpeculativeToNumber(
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
                                                        let r2 = RedundancyEliminationTest::Reduce(
                                                            this as *mut RedundancyEliminationTest,
                                                            to_number2,
                                                        );
                                                        {
                                                            let mut gtest_are_ = AssertionResultExpectation {
                                                                assertion_result: AssertionResult::new_bool_0(
                                                                    r2.Changed(),
                                                                ),
                                                                expected_result: true,
                                                            };
                                                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                                            if !AssertionResultExpectation::to_bool(
                                                                &raw const gtest_are_,
                                                            ) {
                                                                {
                                                                    rt::temp!(t_11, Message);
                                                                    rt::temp!(t_14, string);
                                                                    rt::temp!(t_13, AssertHelper);
                                                                    Message::ctor(t_11.p());
                                                                    let a_12 = t_11.live() as *const Message;
                                                                    AssertHelper::ctor_string_view(t_13.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), __size_: 64, _of: std::marker::PhantomData }, 1336, string::to_string_view({
                                                                        GetBoolAssertionFailureMessage(t_14.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                                        t_14.live()
                                                                    }));
                                                                    AssertHelper::op_assign(t_13.live(), a_12);
                                                                }
                                                                return;
                                                            }
                                                        }
                                                        {
                                                            let mut gtest_ar = rt::room!(AssertionResult);
                                                            {
                                                                rt::temp!(t_17, Matcher<*mut Node, *mut Node>);
                                                                rt::temp!(t_16, Matcher<*mut Node, *mut Node>);
                                                                rt::temp!(
                                                                    t_15,
                                                                    PredicateFormatterFromMatcher_Matcher_Node_ptr
                                                                );
                                                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(
                                                                    t_15.p(),
                                                                    {
                                                                        IsSpeculativeToNumber(t_16.p(), {
                                                                            Matcher::<*mut Node, *mut Node>::ctor_Node_ptr(t_17.p(), index);
                                                                            t_17.live()
                                                                        });
                                                                        t_16.live()
                                                                    },
                                                                );
                                                                PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_15.live(), c"r2.replacement()".as_ptr(), &r2.replacement());
                                                            }
                                                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                                {
                                                                    rt::temp!(t_18, Message);
                                                                    rt::temp!(t_20, AssertHelper);
                                                                    Message::ctor(t_18.p());
                                                                    let a_19 = t_18.live() as *const Message;
                                                                    AssertHelper::ctor(t_20.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(), 1337, AssertionResult::failure_message(&raw const gtest_ar));
                                                                    AssertHelper::op_assign(t_20.live(), a_19);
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

pub static RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsSameType_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsSameType_Test_test_info_() {
    *RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsSameType_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3e9f);
        string::ctor_0(t_1.p(), c"RedundancyEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpeculativeToNumberWithCheckBoundsSameType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RedundancyEliminationTest(),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1315,
            ),
            SuiteApiResolver::<RedundancyEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/redundancy-elimination-unittest.cc".as_ptr(),
                1315,
            ),
            unique_ptr_3e9f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsSameType_Test>,
                >(TestFactoryImpl::<
                    RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsSameType_Test,
                >::internal_new_116bf());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RedundancyEliminationTest_SpeculativeToNumberWithCheckBoundsSameType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RedundancyEliminationTest::dtor(this as *mut RedundancyEliminationTest); }
}
