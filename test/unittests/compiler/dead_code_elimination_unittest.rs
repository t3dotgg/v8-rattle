// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/dead-code-elimination-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_4061_6809d667b8eb4061, __Cr_unique_ptr_6696_96696, make_unique_T_712, unique_ptr_023d,
    unique_ptr_094a, unique_ptr_1a0f, unique_ptr_5dc1, unique_ptr_5f16, unique_ptr_6ae3, unique_ptr_7362,
    unique_ptr_99d2, unique_ptr_aa91, unique_ptr_bb11, unique_ptr_d972, unique_ptr_d986, unique_ptr_dd48,
    unique_ptr_ed71, unique_ptr_f6a7, unique_ptr_fb6c,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::tuple_Matcher_Node_ptr_829d;
use crate::src::base::flags::Flags;
use crate::src::codegen::machine_type::{MachineRepresentation, machine_representation};
use crate::src::common::globals::{BranchHint, branch_hint};
use crate::src::compiler::common_operator::{CommonOperatorBuilder, branch_semantics};
use crate::src::compiler::dead_code_elimination::DeadCodeElimination;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_reducer::{AdvancedReducer_Editor, Reduction};
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::test_::unittests::compiler::graph_reducer_unittest::MockAdvancedReducerEditor;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::{IsDead, IsEffectPhi, IsEnd, IsLoop, IsMerge, IsPhi};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::MakePredicateFormatterFromMatcher_Matcher_Node_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_DeadCodeEliminationTest;
use crate::test_::unittests::test_utils::TestWithNativeContextAndZone;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_nice_strict::StrictMock;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    MockSpec, internal_MockSpec_fn_af0de,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::WithoutMatchers;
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
pub struct DeadCodeEliminationTest {
    pub base: GraphTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_vtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTest),
    pub SetUp: unsafe fn(*mut DeadCodeEliminationTest),
    pub TearDown: unsafe fn(*mut DeadCodeEliminationTest),
    pub TestBody: unsafe fn(*mut DeadCodeEliminationTest),
    pub Setup: unsafe fn(*mut DeadCodeEliminationTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeadCodeEliminationTest_VTABLE: rt::Const<(rt::VTable<DeadCodeEliminationTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeadCodeEliminationTest_vtable {
            destroy: DeadCodeEliminationTest::dtor,
            delete: |p0| unsafe {
                DeadCodeEliminationTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DeadCodeEliminationTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, num_parameters: i32) {
        GraphTest::ctor(this as *mut GraphTest, num_parameters);
        *(this as *mut *const rt::Table) = &raw const DeadCodeEliminationTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphTest::dtor(this as *mut GraphTest); }

    #[inline]
    pub unsafe fn Reduce_Editor_ptr(
        this: *mut Self,
        editor: *mut AdvancedReducer_Editor,
        node: *mut Node,
    ) -> Reduction {
        rt::local!(reducer, DeadCodeElimination);
        DeadCodeElimination::ctor(
            reducer,
            editor,
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        DeadCodeElimination::Reduce(reducer, node)
    }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
        StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
        let _editor = rt::guard(editor);
        Self::Reduce_Editor_ptr(this, editor as *mut AdvancedReducer_Editor, node)
    }
}

pub static kMachineRepresentations: rt::Const<[MachineRepresentation; 8]> = rt::Const::new([
    machine_representation::kBit,
    machine_representation::kWord8,
    machine_representation::kWord16,
    machine_representation::kWord32,
    machine_representation::kWord64,
    machine_representation::kFloat32,
    machine_representation::kFloat64,
    machine_representation::kTagged,
]);

pub const kMaxInputs: i32 = 16;

pub static kOp0: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_kOp0() {
    Operator::ctor(
        kOp0.start(),
        0,
        <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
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
pub struct DeadCodeEliminationTest_GeneralDeadPropagation_Test {
    pub base: DeadCodeEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_GeneralDeadPropagation_Test_vtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTest_GeneralDeadPropagation_Test),
    pub delete: unsafe fn(*mut DeadCodeEliminationTest_GeneralDeadPropagation_Test),
    pub SetUp: unsafe fn(*mut DeadCodeEliminationTest_GeneralDeadPropagation_Test),
    pub TearDown: unsafe fn(*mut DeadCodeEliminationTest_GeneralDeadPropagation_Test),
    pub TestBody: unsafe fn(*mut DeadCodeEliminationTest_GeneralDeadPropagation_Test),
    pub Setup:
        unsafe fn(*mut DeadCodeEliminationTest_GeneralDeadPropagation_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeadCodeEliminationTest_GeneralDeadPropagation_Test_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTest_GeneralDeadPropagation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTest_GeneralDeadPropagation_Test_vtable {
        destroy: DeadCodeEliminationTest_GeneralDeadPropagation_Test::dtor,
        delete: |p0| unsafe {
            DeadCodeEliminationTest_GeneralDeadPropagation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeadCodeEliminationTest_GeneralDeadPropagation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeadCodeEliminationTest_GeneralDeadPropagation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeadCodeEliminationTest::ctor(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DeadCodeEliminationTest_GeneralDeadPropagation_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // General dead propagation
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
        let effect = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let dead = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Dead(GraphTest::common(this as *mut GraphTest)),
        );
        let node = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            kOp0.p(),
            value,
            effect,
            dead,
        );
        let r = DeadCodeEliminationTest::Reduce(this as *mut DeadCodeEliminationTest, node);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        65,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
            {
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsDead(t_6.p());
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static DeadCodeEliminationTest_GeneralDeadPropagation_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeadCodeEliminationTest_GeneralDeadPropagation_Test_test_info_() {
    *DeadCodeEliminationTest_GeneralDeadPropagation_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d972);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GeneralDeadPropagation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_DeadCodeEliminationTest(),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                59,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                59,
            ),
            unique_ptr_d972::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeadCodeEliminationTest_GeneralDeadPropagation_Test>>(
                    TestFactoryImpl::<DeadCodeEliminationTest_GeneralDeadPropagation_Test>::internal_new_4fa44(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTest_GeneralDeadPropagation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeadCodeEliminationTest::dtor(this as *mut DeadCodeEliminationTest); }
}

// -----------------------------------------------------------------------------
// Branch

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_BranchWithDeadControlInput_Test {
    pub base: DeadCodeEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_BranchWithDeadControlInput_Test_vtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTest_BranchWithDeadControlInput_Test),
    pub delete: unsafe fn(*mut DeadCodeEliminationTest_BranchWithDeadControlInput_Test),
    pub SetUp: unsafe fn(*mut DeadCodeEliminationTest_BranchWithDeadControlInput_Test),
    pub TearDown: unsafe fn(*mut DeadCodeEliminationTest_BranchWithDeadControlInput_Test),
    pub TestBody: unsafe fn(*mut DeadCodeEliminationTest_BranchWithDeadControlInput_Test),
    pub Setup: unsafe fn(
        *mut DeadCodeEliminationTest_BranchWithDeadControlInput_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeadCodeEliminationTest_BranchWithDeadControlInput_Test_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTest_BranchWithDeadControlInput_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTest_BranchWithDeadControlInput_Test_vtable {
        destroy: DeadCodeEliminationTest_BranchWithDeadControlInput_Test::dtor,
        delete: |p0| unsafe {
            DeadCodeEliminationTest_BranchWithDeadControlInput_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeadCodeEliminationTest_BranchWithDeadControlInput_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeadCodeEliminationTest_BranchWithDeadControlInput_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeadCodeEliminationTest::ctor(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DeadCodeEliminationTest_BranchWithDeadControlInput_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Branch
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for hint in rt::values_in(DeadCodeEliminationTest_BranchWithDeadControlInput_Test_TestBody_kHints.p()) {
            let mut hint_done = false;
            while !hint_done {
                {
                    rt::local!(gtest_trace_77, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_77,
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            77,
                            Message::op_shl_BranchHint(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<5>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"hint".as_ptr() as *const [i8; 5],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                hint,
                            ),
                        );
                    }
                    let _gtest_trace_77 = rt::guard(gtest_trace_77);
                    while !hint_done {
                        let r = DeadCodeEliminationTest::Reduce(
                            this as *mut DeadCodeEliminationTest,
                            TFGraph::NewNode_Node_ptr_Node_ptr(
                                GraphTest::graph(this as *mut GraphTest),
                                CommonOperatorBuilder::Branch(
                                    GraphTest::common(this as *mut GraphTest),
                                    hint,
                                    branch_semantics::kUnspecified,
                                ),
                                GraphTest::Parameter(this as *mut GraphTest, 0),
                                TFGraph::NewNode(
                                    GraphTest::graph(this as *mut GraphTest),
                                    CommonOperatorBuilder::Dead(GraphTest::common(this as *mut GraphTest)),
                                ),
                            ),
                        );
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                expected_result: true,
                            };
                            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_5, basic_string<i8>);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::ctor(t_2.p());
                                    let a_3 = t_2.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_4.p(),
                                        TestPartResult::kFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"../../test/unittests/compiler/dead-code-elimination-unittest.cc"
                                                .as_ptr(),
                                            __size_: 63,
                                            _of: std::marker::PhantomData,
                                        },
                                        81,
                                        <basic_string<i8>>::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_5.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"r.Changed()".as_ptr(),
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
                            {
                                rt::temp!(t_7, Matcher<*mut Node>);
                                rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                                    IsDead(t_7.p());
                                    t_7.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"r.replacement()".as_ptr(), &r.replacement());
                            }
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_8, Message);
                                    rt::temp!(t_10, AssertHelper);
                                    Message::ctor(t_8.p());
                                    let a_9 = t_8.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_10.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                                        82,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_10.live(), a_9);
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

pub static DeadCodeEliminationTest_BranchWithDeadControlInput_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DeadCodeEliminationTest_BranchWithDeadControlInput_Test_test_info_() {
    *DeadCodeEliminationTest_BranchWithDeadControlInput_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f6a7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchWithDeadControlInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_DeadCodeEliminationTest(),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                74,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                74,
            ),
            unique_ptr_f6a7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeadCodeEliminationTest_BranchWithDeadControlInput_Test>>(
                    TestFactoryImpl::<DeadCodeEliminationTest_BranchWithDeadControlInput_Test>::internal_new_b4653(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTest_BranchWithDeadControlInput_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeadCodeEliminationTest::dtor(this as *mut DeadCodeEliminationTest); }
}

pub static DeadCodeEliminationTest_BranchWithDeadControlInput_Test_TestBody_kHints: rt::Const<[BranchHint; 3]> =
    rt::Const::new([branch_hint::kNone, branch_hint::kTrue, branch_hint::kFalse]);

// -----------------------------------------------------------------------------
// IfTrue

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_IfTrueWithDeadInput_Test {
    pub base: DeadCodeEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_IfTrueWithDeadInput_Test_vtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTest_IfTrueWithDeadInput_Test),
    pub delete: unsafe fn(*mut DeadCodeEliminationTest_IfTrueWithDeadInput_Test),
    pub SetUp: unsafe fn(*mut DeadCodeEliminationTest_IfTrueWithDeadInput_Test),
    pub TearDown: unsafe fn(*mut DeadCodeEliminationTest_IfTrueWithDeadInput_Test),
    pub TestBody: unsafe fn(*mut DeadCodeEliminationTest_IfTrueWithDeadInput_Test),
    pub Setup:
        unsafe fn(*mut DeadCodeEliminationTest_IfTrueWithDeadInput_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeadCodeEliminationTest_IfTrueWithDeadInput_Test_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTest_IfTrueWithDeadInput_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTest_IfTrueWithDeadInput_Test_vtable {
        destroy: DeadCodeEliminationTest_IfTrueWithDeadInput_Test::dtor,
        delete: |p0| unsafe {
            DeadCodeEliminationTest_IfTrueWithDeadInput_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeadCodeEliminationTest_IfTrueWithDeadInput_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeadCodeEliminationTest_IfTrueWithDeadInput_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeadCodeEliminationTest::ctor(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DeadCodeEliminationTest_IfTrueWithDeadInput_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // IfTrue
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let r = DeadCodeEliminationTest::Reduce(
            this as *mut DeadCodeEliminationTest,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
                TFGraph::NewNode(
                    GraphTest::graph(this as *mut GraphTest),
                    CommonOperatorBuilder::Dead(GraphTest::common(this as *mut GraphTest)),
                ),
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        94,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
            {
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsDead(t_6.p());
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        95,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static DeadCodeEliminationTest_IfTrueWithDeadInput_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeadCodeEliminationTest_IfTrueWithDeadInput_Test_test_info_() {
    *DeadCodeEliminationTest_IfTrueWithDeadInput_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_023d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IfTrueWithDeadInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_DeadCodeEliminationTest(),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                91,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                91,
            ),
            unique_ptr_023d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeadCodeEliminationTest_IfTrueWithDeadInput_Test>>(
                    TestFactoryImpl::<DeadCodeEliminationTest_IfTrueWithDeadInput_Test>::internal_new_10cb4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTest_IfTrueWithDeadInput_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeadCodeEliminationTest::dtor(this as *mut DeadCodeEliminationTest); }
}

// -----------------------------------------------------------------------------
// IfFalse

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_IfFalseWithDeadInput_Test {
    pub base: DeadCodeEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_IfFalseWithDeadInput_Test_vtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTest_IfFalseWithDeadInput_Test),
    pub delete: unsafe fn(*mut DeadCodeEliminationTest_IfFalseWithDeadInput_Test),
    pub SetUp: unsafe fn(*mut DeadCodeEliminationTest_IfFalseWithDeadInput_Test),
    pub TearDown: unsafe fn(*mut DeadCodeEliminationTest_IfFalseWithDeadInput_Test),
    pub TestBody: unsafe fn(*mut DeadCodeEliminationTest_IfFalseWithDeadInput_Test),
    pub Setup:
        unsafe fn(*mut DeadCodeEliminationTest_IfFalseWithDeadInput_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeadCodeEliminationTest_IfFalseWithDeadInput_Test_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTest_IfFalseWithDeadInput_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTest_IfFalseWithDeadInput_Test_vtable {
        destroy: DeadCodeEliminationTest_IfFalseWithDeadInput_Test::dtor,
        delete: |p0| unsafe {
            DeadCodeEliminationTest_IfFalseWithDeadInput_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeadCodeEliminationTest_IfFalseWithDeadInput_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeadCodeEliminationTest_IfFalseWithDeadInput_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeadCodeEliminationTest::ctor(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DeadCodeEliminationTest_IfFalseWithDeadInput_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // IfFalse
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let r = DeadCodeEliminationTest::Reduce(
            this as *mut DeadCodeEliminationTest,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
                TFGraph::NewNode(
                    GraphTest::graph(this as *mut GraphTest),
                    CommonOperatorBuilder::Dead(GraphTest::common(this as *mut GraphTest)),
                ),
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        106,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
            {
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsDead(t_6.p());
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static DeadCodeEliminationTest_IfFalseWithDeadInput_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeadCodeEliminationTest_IfFalseWithDeadInput_Test_test_info_() {
    *DeadCodeEliminationTest_IfFalseWithDeadInput_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aa91);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IfFalseWithDeadInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_DeadCodeEliminationTest(),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                103,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                103,
            ),
            unique_ptr_aa91::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeadCodeEliminationTest_IfFalseWithDeadInput_Test>>(
                    TestFactoryImpl::<DeadCodeEliminationTest_IfFalseWithDeadInput_Test>::internal_new_acc20(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTest_IfFalseWithDeadInput_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeadCodeEliminationTest::dtor(this as *mut DeadCodeEliminationTest); }
}

// -----------------------------------------------------------------------------
// IfSuccess

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_IfSuccessWithDeadInput_Test {
    pub base: DeadCodeEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_IfSuccessWithDeadInput_Test_vtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTest_IfSuccessWithDeadInput_Test),
    pub delete: unsafe fn(*mut DeadCodeEliminationTest_IfSuccessWithDeadInput_Test),
    pub SetUp: unsafe fn(*mut DeadCodeEliminationTest_IfSuccessWithDeadInput_Test),
    pub TearDown: unsafe fn(*mut DeadCodeEliminationTest_IfSuccessWithDeadInput_Test),
    pub TestBody: unsafe fn(*mut DeadCodeEliminationTest_IfSuccessWithDeadInput_Test),
    pub Setup:
        unsafe fn(*mut DeadCodeEliminationTest_IfSuccessWithDeadInput_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeadCodeEliminationTest_IfSuccessWithDeadInput_Test_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTest_IfSuccessWithDeadInput_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTest_IfSuccessWithDeadInput_Test_vtable {
        destroy: DeadCodeEliminationTest_IfSuccessWithDeadInput_Test::dtor,
        delete: |p0| unsafe {
            DeadCodeEliminationTest_IfSuccessWithDeadInput_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeadCodeEliminationTest_IfSuccessWithDeadInput_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeadCodeEliminationTest_IfSuccessWithDeadInput_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeadCodeEliminationTest::ctor(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DeadCodeEliminationTest_IfSuccessWithDeadInput_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // IfSuccess
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let r = DeadCodeEliminationTest::Reduce(
            this as *mut DeadCodeEliminationTest,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfSuccess(GraphTest::common(this as *mut GraphTest)),
                TFGraph::NewNode(
                    GraphTest::graph(this as *mut GraphTest),
                    CommonOperatorBuilder::Dead(GraphTest::common(this as *mut GraphTest)),
                ),
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        118,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
            {
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsDead(t_6.p());
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static DeadCodeEliminationTest_IfSuccessWithDeadInput_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeadCodeEliminationTest_IfSuccessWithDeadInput_Test_test_info_() {
    *DeadCodeEliminationTest_IfSuccessWithDeadInput_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4061_6809d667b8eb4061);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IfSuccessWithDeadInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_DeadCodeEliminationTest(),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                115,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                115,
            ),
            __Cr_unique_ptr_4061_6809d667b8eb4061::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeadCodeEliminationTest_IfSuccessWithDeadInput_Test>>(
                    TestFactoryImpl::<DeadCodeEliminationTest_IfSuccessWithDeadInput_Test>::internal_new_80ef2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTest_IfSuccessWithDeadInput_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeadCodeEliminationTest::dtor(this as *mut DeadCodeEliminationTest); }
}

// -----------------------------------------------------------------------------
// IfException

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_IfExceptionWithDeadControlInput_Test {
    pub base: DeadCodeEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_IfExceptionWithDeadControlInput_Test_vtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTest_IfExceptionWithDeadControlInput_Test),
    pub delete: unsafe fn(*mut DeadCodeEliminationTest_IfExceptionWithDeadControlInput_Test),
    pub SetUp: unsafe fn(*mut DeadCodeEliminationTest_IfExceptionWithDeadControlInput_Test),
    pub TearDown: unsafe fn(*mut DeadCodeEliminationTest_IfExceptionWithDeadControlInput_Test),
    pub TestBody: unsafe fn(*mut DeadCodeEliminationTest_IfExceptionWithDeadControlInput_Test),
    pub Setup: unsafe fn(
        *mut DeadCodeEliminationTest_IfExceptionWithDeadControlInput_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeadCodeEliminationTest_IfExceptionWithDeadControlInput_Test_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTest_IfExceptionWithDeadControlInput_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTest_IfExceptionWithDeadControlInput_Test_vtable {
        destroy: DeadCodeEliminationTest_IfExceptionWithDeadControlInput_Test::dtor,
        delete: |p0| unsafe {
            DeadCodeEliminationTest_IfExceptionWithDeadControlInput_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeadCodeEliminationTest_IfExceptionWithDeadControlInput_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeadCodeEliminationTest_IfExceptionWithDeadControlInput_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeadCodeEliminationTest::ctor(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DeadCodeEliminationTest_IfExceptionWithDeadControlInput_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // IfException
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let r = DeadCodeEliminationTest::Reduce(
            this as *mut DeadCodeEliminationTest,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::IfException(GraphTest::common(this as *mut GraphTest)),
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
                TFGraph::NewNode(
                    GraphTest::graph(this as *mut GraphTest),
                    CommonOperatorBuilder::Dead(GraphTest::common(this as *mut GraphTest)),
                ),
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        131,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
            {
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsDead(t_6.p());
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static DeadCodeEliminationTest_IfExceptionWithDeadControlInput_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DeadCodeEliminationTest_IfExceptionWithDeadControlInput_Test_test_info_() {
    *DeadCodeEliminationTest_IfExceptionWithDeadControlInput_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5f16);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IfExceptionWithDeadControlInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_DeadCodeEliminationTest(),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                127,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                127,
            ),
            unique_ptr_5f16::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DeadCodeEliminationTest_IfExceptionWithDeadControlInput_Test>,
                >(TestFactoryImpl::<
                    DeadCodeEliminationTest_IfExceptionWithDeadControlInput_Test,
                >::internal_new_20e25());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTest_IfExceptionWithDeadControlInput_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeadCodeEliminationTest::dtor(this as *mut DeadCodeEliminationTest); }
}

// -----------------------------------------------------------------------------
// End

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_EndWithDeadAndStart_Test {
    pub base: DeadCodeEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_EndWithDeadAndStart_Test_vtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTest_EndWithDeadAndStart_Test),
    pub delete: unsafe fn(*mut DeadCodeEliminationTest_EndWithDeadAndStart_Test),
    pub SetUp: unsafe fn(*mut DeadCodeEliminationTest_EndWithDeadAndStart_Test),
    pub TearDown: unsafe fn(*mut DeadCodeEliminationTest_EndWithDeadAndStart_Test),
    pub TestBody: unsafe fn(*mut DeadCodeEliminationTest_EndWithDeadAndStart_Test),
    pub Setup:
        unsafe fn(*mut DeadCodeEliminationTest_EndWithDeadAndStart_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeadCodeEliminationTest_EndWithDeadAndStart_Test_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTest_EndWithDeadAndStart_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTest_EndWithDeadAndStart_Test_vtable {
        destroy: DeadCodeEliminationTest_EndWithDeadAndStart_Test::dtor,
        delete: |p0| unsafe {
            DeadCodeEliminationTest_EndWithDeadAndStart_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeadCodeEliminationTest_EndWithDeadAndStart_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeadCodeEliminationTest_EndWithDeadAndStart_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeadCodeEliminationTest::ctor(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DeadCodeEliminationTest_EndWithDeadAndStart_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // End
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let dead = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Dead(GraphTest::common(this as *mut GraphTest)),
        );
        let start = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let r = DeadCodeEliminationTest::Reduce(
            this as *mut DeadCodeEliminationTest,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::End(GraphTest::common(this as *mut GraphTest), 2),
                dead,
                start,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        144,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
            {
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsEnd(t_6.p(), {
                        <Matcher<*mut Node>>::ctor_Node_ptr(t_7.p(), start);
                        t_7.live()
                    });
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static DeadCodeEliminationTest_EndWithDeadAndStart_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeadCodeEliminationTest_EndWithDeadAndStart_Test_test_info_() {
    *DeadCodeEliminationTest_EndWithDeadAndStart_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_99d2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EndWithDeadAndStart".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_DeadCodeEliminationTest(),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                140,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                140,
            ),
            unique_ptr_99d2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeadCodeEliminationTest_EndWithDeadAndStart_Test>>(
                    TestFactoryImpl::<DeadCodeEliminationTest_EndWithDeadAndStart_Test>::internal_new_c54f0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTest_EndWithDeadAndStart_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeadCodeEliminationTest::dtor(this as *mut DeadCodeEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_EndWithOnlyDeadInputs_Test {
    pub base: DeadCodeEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_EndWithOnlyDeadInputs_Test_vtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTest_EndWithOnlyDeadInputs_Test),
    pub delete: unsafe fn(*mut DeadCodeEliminationTest_EndWithOnlyDeadInputs_Test),
    pub SetUp: unsafe fn(*mut DeadCodeEliminationTest_EndWithOnlyDeadInputs_Test),
    pub TearDown: unsafe fn(*mut DeadCodeEliminationTest_EndWithOnlyDeadInputs_Test),
    pub TestBody: unsafe fn(*mut DeadCodeEliminationTest_EndWithOnlyDeadInputs_Test),
    pub Setup:
        unsafe fn(*mut DeadCodeEliminationTest_EndWithOnlyDeadInputs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeadCodeEliminationTest_EndWithOnlyDeadInputs_Test_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTest_EndWithOnlyDeadInputs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTest_EndWithOnlyDeadInputs_Test_vtable {
        destroy: DeadCodeEliminationTest_EndWithOnlyDeadInputs_Test::dtor,
        delete: |p0| unsafe {
            DeadCodeEliminationTest_EndWithOnlyDeadInputs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeadCodeEliminationTest_EndWithOnlyDeadInputs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeadCodeEliminationTest_EndWithOnlyDeadInputs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeadCodeEliminationTest::ctor(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DeadCodeEliminationTest_EndWithOnlyDeadInputs_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(inputs, [*mut Node; kMaxInputs as usize]);
        let mut input_count_i: i32 = 1;
        while input_count_i <= kMaxInputs - 1 {
            let mut input_count_done = false;
            while !input_count_done {
                let input_count = input_count_i;
                while !input_count_done {
                    {
                        rt::local!(gtest_trace_151, ScopedTrace);
                        {
                            rt::temp!(t_1, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_151,
                                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                                151,
                                Message::op_shl_i32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<12>(
                                            {
                                                Message::ctor(t_1.p());
                                                t_1.live()
                                            },
                                            c"input_count".as_ptr() as *const [i8; 12],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    input_count,
                                ),
                            );
                        }
                        let _gtest_trace_151 = rt::guard(gtest_trace_151);
                        while !input_count_done {
                            for i in 0..input_count {
                                *(inputs as *mut *mut Node).offset(i as isize) = TFGraph::NewNode(
                                    GraphTest::graph(this as *mut GraphTest),
                                    CommonOperatorBuilder::Dead(GraphTest::common(this as *mut GraphTest)),
                                );
                            }
                            let r = DeadCodeEliminationTest::Reduce(
                                this as *mut DeadCodeEliminationTest,
                                TFGraph::NewNode_i32(
                                    GraphTest::graph(this as *mut GraphTest),
                                    CommonOperatorBuilder::End(
                                        GraphTest::common(this as *mut GraphTest),
                                        input_count as usize,
                                    ),
                                    input_count,
                                    inputs as *const *mut Node,
                                    false,
                                ),
                            );
                            {
                                let mut gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                    expected_result: true,
                                };
                                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t_2, Message);
                                        rt::temp!(t_5, basic_string<i8>);
                                        rt::temp!(t_4, AssertHelper);
                                        Message::ctor(t_2.p());
                                        let a_3 = t_2.live() as *const Message;
                                        AssertHelper::ctor_string_view(
                                            t_4.p(),
                                            TestPartResult::kFatalFailure,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_:
                                                    c"../../test/unittests/compiler/dead-code-elimination-unittest.cc"
                                                        .as_ptr(),
                                                __size_: 63,
                                                _of: std::marker::PhantomData,
                                            },
                                            157,
                                            <basic_string<i8>>::to_string_view({
                                                GetBoolAssertionFailureMessage(
                                                    t_5.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"r.Changed()".as_ptr(),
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
                                {
                                    rt::temp!(t_7, Matcher<*mut Node>);
                                    rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                    MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                                        IsDead(t_7.p());
                                        t_7.live()
                                    });
                                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"r.replacement()".as_ptr(), &r.replacement());
                                }
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_8, Message);
                                        rt::temp!(t_10, AssertHelper);
                                        Message::ctor(t_8.p());
                                        let a_9 = t_8.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_10.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                                            158,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_10.live(), a_9);
                                    }
                                }
                            }
                            input_count_done = true;
                        }
                    }
                }
            }
            input_count_i = input_count_i.wrapping_add(1);
        }
    }
}

pub static DeadCodeEliminationTest_EndWithOnlyDeadInputs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeadCodeEliminationTest_EndWithOnlyDeadInputs_Test_test_info_() {
    *DeadCodeEliminationTest_EndWithOnlyDeadInputs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dd48);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EndWithOnlyDeadInputs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_DeadCodeEliminationTest(),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                149,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                149,
            ),
            unique_ptr_dd48::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeadCodeEliminationTest_EndWithOnlyDeadInputs_Test>>(
                    TestFactoryImpl::<DeadCodeEliminationTest_EndWithOnlyDeadInputs_Test>::internal_new_e2081(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTest_EndWithOnlyDeadInputs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeadCodeEliminationTest::dtor(this as *mut DeadCodeEliminationTest); }
}

// -----------------------------------------------------------------------------
// Merge

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_MergeWithOnlyDeadInputs_Test {
    pub base: DeadCodeEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_MergeWithOnlyDeadInputs_Test_vtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTest_MergeWithOnlyDeadInputs_Test),
    pub delete: unsafe fn(*mut DeadCodeEliminationTest_MergeWithOnlyDeadInputs_Test),
    pub SetUp: unsafe fn(*mut DeadCodeEliminationTest_MergeWithOnlyDeadInputs_Test),
    pub TearDown: unsafe fn(*mut DeadCodeEliminationTest_MergeWithOnlyDeadInputs_Test),
    pub TestBody: unsafe fn(*mut DeadCodeEliminationTest_MergeWithOnlyDeadInputs_Test),
    pub Setup:
        unsafe fn(*mut DeadCodeEliminationTest_MergeWithOnlyDeadInputs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeadCodeEliminationTest_MergeWithOnlyDeadInputs_Test_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTest_MergeWithOnlyDeadInputs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTest_MergeWithOnlyDeadInputs_Test_vtable {
        destroy: DeadCodeEliminationTest_MergeWithOnlyDeadInputs_Test::dtor,
        delete: |p0| unsafe {
            DeadCodeEliminationTest_MergeWithOnlyDeadInputs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeadCodeEliminationTest_MergeWithOnlyDeadInputs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeadCodeEliminationTest_MergeWithOnlyDeadInputs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeadCodeEliminationTest::ctor(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DeadCodeEliminationTest_MergeWithOnlyDeadInputs_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Merge
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(inputs, [*mut Node; (kMaxInputs + 1) as usize]);
        let mut input_count_i: i32 = 1;
        while input_count_i <= kMaxInputs - 1 {
            let mut input_count_done = false;
            while !input_count_done {
                let input_count = input_count_i;
                while !input_count_done {
                    {
                        rt::local!(gtest_trace_169, ScopedTrace);
                        {
                            rt::temp!(t_1, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_169,
                                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                                169,
                                Message::op_shl_i32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<12>(
                                            {
                                                Message::ctor(t_1.p());
                                                t_1.live()
                                            },
                                            c"input_count".as_ptr() as *const [i8; 12],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    input_count,
                                ),
                            );
                        }
                        let _gtest_trace_169 = rt::guard(gtest_trace_169);
                        while !input_count_done {
                            for i in 0..input_count {
                                *(inputs as *mut *mut Node).offset(i as isize) = TFGraph::NewNode(
                                    GraphTest::graph(this as *mut GraphTest),
                                    CommonOperatorBuilder::Dead(GraphTest::common(this as *mut GraphTest)),
                                );
                            }
                            let r = DeadCodeEliminationTest::Reduce(
                                this as *mut DeadCodeEliminationTest,
                                TFGraph::NewNode_i32(
                                    GraphTest::graph(this as *mut GraphTest),
                                    CommonOperatorBuilder::Merge(
                                        GraphTest::common(this as *mut GraphTest),
                                        input_count,
                                    ),
                                    input_count,
                                    inputs as *const *mut Node,
                                    false,
                                ),
                            );
                            {
                                let mut gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                    expected_result: true,
                                };
                                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t_2, Message);
                                        rt::temp!(t_5, basic_string<i8>);
                                        rt::temp!(t_4, AssertHelper);
                                        Message::ctor(t_2.p());
                                        let a_3 = t_2.live() as *const Message;
                                        AssertHelper::ctor_string_view(
                                            t_4.p(),
                                            TestPartResult::kFatalFailure,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_:
                                                    c"../../test/unittests/compiler/dead-code-elimination-unittest.cc"
                                                        .as_ptr(),
                                                __size_: 63,
                                                _of: std::marker::PhantomData,
                                            },
                                            175,
                                            <basic_string<i8>>::to_string_view({
                                                GetBoolAssertionFailureMessage(
                                                    t_5.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"r.Changed()".as_ptr(),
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
                                {
                                    rt::temp!(t_7, Matcher<*mut Node>);
                                    rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                    MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                                        IsDead(t_7.p());
                                        t_7.live()
                                    });
                                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"r.replacement()".as_ptr(), &r.replacement());
                                }
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_8, Message);
                                        rt::temp!(t_10, AssertHelper);
                                        Message::ctor(t_8.p());
                                        let a_9 = t_8.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_10.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                                            176,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_10.live(), a_9);
                                    }
                                }
                            }
                            input_count_done = true;
                        }
                    }
                }
            }
            input_count_i = input_count_i.wrapping_add(1);
        }
    }
}

pub static DeadCodeEliminationTest_MergeWithOnlyDeadInputs_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DeadCodeEliminationTest_MergeWithOnlyDeadInputs_Test_test_info_() {
    *DeadCodeEliminationTest_MergeWithOnlyDeadInputs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_094a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergeWithOnlyDeadInputs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_DeadCodeEliminationTest(),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                167,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                167,
            ),
            unique_ptr_094a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeadCodeEliminationTest_MergeWithOnlyDeadInputs_Test>>(
                    TestFactoryImpl::<DeadCodeEliminationTest_MergeWithOnlyDeadInputs_Test>::internal_new_4b401(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTest_MergeWithOnlyDeadInputs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeadCodeEliminationTest::dtor(this as *mut DeadCodeEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_MergeWithOneLiveAndOneDeadInput_Test {
    pub base: DeadCodeEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_MergeWithOneLiveAndOneDeadInput_Test_vtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTest_MergeWithOneLiveAndOneDeadInput_Test),
    pub delete: unsafe fn(*mut DeadCodeEliminationTest_MergeWithOneLiveAndOneDeadInput_Test),
    pub SetUp: unsafe fn(*mut DeadCodeEliminationTest_MergeWithOneLiveAndOneDeadInput_Test),
    pub TearDown: unsafe fn(*mut DeadCodeEliminationTest_MergeWithOneLiveAndOneDeadInput_Test),
    pub TestBody: unsafe fn(*mut DeadCodeEliminationTest_MergeWithOneLiveAndOneDeadInput_Test),
    pub Setup: unsafe fn(
        *mut DeadCodeEliminationTest_MergeWithOneLiveAndOneDeadInput_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeadCodeEliminationTest_MergeWithOneLiveAndOneDeadInput_Test_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTest_MergeWithOneLiveAndOneDeadInput_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTest_MergeWithOneLiveAndOneDeadInput_Test_vtable {
        destroy: DeadCodeEliminationTest_MergeWithOneLiveAndOneDeadInput_Test::dtor,
        delete: |p0| unsafe {
            DeadCodeEliminationTest_MergeWithOneLiveAndOneDeadInput_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeadCodeEliminationTest_MergeWithOneLiveAndOneDeadInput_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeadCodeEliminationTest_MergeWithOneLiveAndOneDeadInput_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeadCodeEliminationTest::ctor(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DeadCodeEliminationTest_MergeWithOneLiveAndOneDeadInput_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let v0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let v1 = GraphTest::Parameter(this as *mut GraphTest, 1);
        let c0 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            kOp0.p(),
            v0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let c1 = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Dead(GraphTest::common(this as *mut GraphTest)),
        );
        let e0 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            kOp0.p(),
            v0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            c0,
        );
        let e1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            kOp0.p(),
            v1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            c1,
        );
        let merge = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
            c0,
            c1,
        );
        let phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Phi(GraphTest::common(this as *mut GraphTest), machine_representation::kTagged, 2),
            v0,
            v1,
            merge,
        );
        let ephi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::EffectPhi(GraphTest::common(this as *mut GraphTest), 2),
            e0,
            e1,
            merge,
        );
        rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
        StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
        let _editor = rt::guard(editor);
        {
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_3, Matcher<*mut Node>);
            rt::temp!(t_1, MockSpec<tuple_Matcher_Node_ptr_829d>);
            MockAdvancedReducerEditor::gmock_Replace(
                t_1.p(),
                editor as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_2.p(), phi);
                    t_2.live()
                },
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_3.p(), v0);
                    t_3.live()
                },
            );
            MockSpec::<tuple_Matcher_Node_ptr_829d>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_a18a4(
                MockSpec::<tuple_Matcher_Node_ptr_829d>::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                194,
                c"editor".as_ptr(),
                c"Replace(phi, v0)".as_ptr(),
            );
        }
        {
            rt::temp!(t_6, Matcher<*mut Node>);
            rt::temp!(t_7, Matcher<*mut Node>);
            rt::temp!(t_5, MockSpec<tuple_Matcher_Node_ptr_829d>);
            MockAdvancedReducerEditor::gmock_Replace(
                t_5.p(),
                editor as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_6.p(), ephi);
                    t_6.live()
                },
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_7.p(), e0);
                    t_7.live()
                },
            );
            MockSpec::<tuple_Matcher_Node_ptr_829d>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_a18a4(
                MockSpec::<tuple_Matcher_Node_ptr_829d>::call(
                    t_5.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                195,
                c"editor".as_ptr(),
                c"Replace(ephi, e0)".as_ptr(),
            );
        }
        let r = DeadCodeEliminationTest::Reduce_Editor_ptr(
            this as *mut DeadCodeEliminationTest,
            editor as *mut AdvancedReducer_Editor,
            merge,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        197,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
                c"c0".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const c0,
                &r.replacement(),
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
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static DeadCodeEliminationTest_MergeWithOneLiveAndOneDeadInput_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DeadCodeEliminationTest_MergeWithOneLiveAndOneDeadInput_Test_test_info_() {
    *DeadCodeEliminationTest_MergeWithOneLiveAndOneDeadInput_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6696_96696);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergeWithOneLiveAndOneDeadInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_DeadCodeEliminationTest(),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                181,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                181,
            ),
            __Cr_unique_ptr_6696_96696::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DeadCodeEliminationTest_MergeWithOneLiveAndOneDeadInput_Test>,
                >(TestFactoryImpl::<
                    DeadCodeEliminationTest_MergeWithOneLiveAndOneDeadInput_Test,
                >::internal_new_58a6e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTest_MergeWithOneLiveAndOneDeadInput_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeadCodeEliminationTest::dtor(this as *mut DeadCodeEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_MergeWithTwoLiveAndTwoDeadInputs_Test {
    pub base: DeadCodeEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_MergeWithTwoLiveAndTwoDeadInputs_Test_vtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTest_MergeWithTwoLiveAndTwoDeadInputs_Test),
    pub delete: unsafe fn(*mut DeadCodeEliminationTest_MergeWithTwoLiveAndTwoDeadInputs_Test),
    pub SetUp: unsafe fn(*mut DeadCodeEliminationTest_MergeWithTwoLiveAndTwoDeadInputs_Test),
    pub TearDown: unsafe fn(*mut DeadCodeEliminationTest_MergeWithTwoLiveAndTwoDeadInputs_Test),
    pub TestBody: unsafe fn(*mut DeadCodeEliminationTest_MergeWithTwoLiveAndTwoDeadInputs_Test),
    pub Setup: unsafe fn(
        *mut DeadCodeEliminationTest_MergeWithTwoLiveAndTwoDeadInputs_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeadCodeEliminationTest_MergeWithTwoLiveAndTwoDeadInputs_Test_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTest_MergeWithTwoLiveAndTwoDeadInputs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTest_MergeWithTwoLiveAndTwoDeadInputs_Test_vtable {
        destroy: DeadCodeEliminationTest_MergeWithTwoLiveAndTwoDeadInputs_Test::dtor,
        delete: |p0| unsafe {
            DeadCodeEliminationTest_MergeWithTwoLiveAndTwoDeadInputs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeadCodeEliminationTest_MergeWithTwoLiveAndTwoDeadInputs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeadCodeEliminationTest_MergeWithTwoLiveAndTwoDeadInputs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeadCodeEliminationTest::ctor(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DeadCodeEliminationTest_MergeWithTwoLiveAndTwoDeadInputs_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let v0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let v1 = GraphTest::Parameter(this as *mut GraphTest, 1);
        let v2 = GraphTest::Parameter(this as *mut GraphTest, 2);
        let v3 = GraphTest::Parameter(this as *mut GraphTest, 3);
        let c0 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            kOp0.p(),
            v0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let c1 = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Dead(GraphTest::common(this as *mut GraphTest)),
        );
        let c2 = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Dead(GraphTest::common(this as *mut GraphTest)),
        );
        let c3 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            kOp0.p(),
            v3,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            c0,
        );
        let e0 = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let e1 =
            TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), kOp0.p(), v1, e0, c0);
        let e2 =
            TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), kOp0.p(), v2, e1, c0);
        let e3 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            kOp0.p(),
            v3,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            c3,
        );
        let merge = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 4),
            c0,
            c1,
            c2,
            c3,
        );
        let phi = TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Phi(GraphTest::common(this as *mut GraphTest), machine_representation::kTagged, 4),
            v0,
            v1,
            v2,
            v3,
            merge,
        );
        let ephi = TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::EffectPhi(GraphTest::common(this as *mut GraphTest), 4),
            e0,
            e1,
            e2,
            e3,
            merge,
        );
        rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
        StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
        let _editor = rt::guard(editor);
        {
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_1, internal_MockSpec_fn_af0de);
            MockAdvancedReducerEditor::gmock_Revisit(t_1.p(), editor as *mut MockAdvancedReducerEditor, {
                <Matcher<*mut Node>>::ctor_Node_ptr(t_2.p(), phi);
                t_2.live()
            });
            internal_MockSpec_fn_af0de::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_97a2a(
                internal_MockSpec_fn_af0de::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                222,
                c"editor".as_ptr(),
                c"Revisit(phi)".as_ptr(),
            );
        }
        {
            rt::temp!(t_5, Matcher<*mut Node>);
            rt::temp!(t_4, internal_MockSpec_fn_af0de);
            MockAdvancedReducerEditor::gmock_Revisit(t_4.p(), editor as *mut MockAdvancedReducerEditor, {
                <Matcher<*mut Node>>::ctor_Node_ptr(t_5.p(), ephi);
                t_5.live()
            });
            internal_MockSpec_fn_af0de::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_97a2a(
                internal_MockSpec_fn_af0de::call(
                    t_4.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                223,
                c"editor".as_ptr(),
                c"Revisit(ephi)".as_ptr(),
            );
        }
        let r = DeadCodeEliminationTest::Reduce_Editor_ptr(
            this as *mut DeadCodeEliminationTest,
            editor as *mut AdvancedReducer_Editor,
            merge,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        225,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_13, Matcher<*mut Node>);
                rt::temp!(t_14, Matcher<*mut Node>);
                rt::temp!(t_12, Matcher<*mut Node>);
                rt::temp!(t_11, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_11.p(), {
                    IsMerge(
                        t_12.p(),
                        {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_13.p(), c0);
                            t_13.live()
                        },
                        {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_14.p(), c3);
                            t_14.live()
                        },
                    );
                    t_12.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_11.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        226,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_20, Matcher<MachineRepresentation>);
                rt::temp!(t_21, Matcher<*mut Node>);
                rt::temp!(t_22, Matcher<*mut Node>);
                rt::temp!(t_23, Matcher<*mut Node>);
                rt::temp!(t_19, Matcher<*mut Node>);
                rt::temp!(t_18, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_18.p(), {
                    IsPhi(
                        t_19.p(),
                        {
                            <Matcher<MachineRepresentation>>::ctor_MachineRepresentation(
                                t_20.p(),
                                machine_representation::kTagged,
                            );
                            t_20.live()
                        },
                        {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_21.p(), v0);
                            t_21.live()
                        },
                        {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_22.p(), v3);
                            t_22.live()
                        },
                        {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_23.p(), r.replacement());
                            t_23.live()
                        },
                    );
                    t_19.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_18.live(), c"phi".as_ptr(), &raw const phi);
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        228,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_29, Matcher<*mut Node>);
                rt::temp!(t_30, Matcher<*mut Node>);
                rt::temp!(t_31, Matcher<*mut Node>);
                rt::temp!(t_28, Matcher<*mut Node>);
                rt::temp!(t_27, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_27.p(), {
                    IsEffectPhi(
                        t_28.p(),
                        {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_29.p(), e0);
                            t_29.live()
                        },
                        {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_30.p(), e3);
                            t_30.live()
                        },
                        {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_31.p(), r.replacement());
                            t_31.live()
                        },
                    );
                    t_28.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_27.live(), c"ephi".as_ptr(), &raw const ephi);
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor(
                        t_34.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        229,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
                }
            }
        }
    }
}

pub static DeadCodeEliminationTest_MergeWithTwoLiveAndTwoDeadInputs_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DeadCodeEliminationTest_MergeWithTwoLiveAndTwoDeadInputs_Test_test_info_() {
    *DeadCodeEliminationTest_MergeWithTwoLiveAndTwoDeadInputs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ed71);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergeWithTwoLiveAndTwoDeadInputs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_DeadCodeEliminationTest(),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                202,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                202,
            ),
            unique_ptr_ed71::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DeadCodeEliminationTest_MergeWithTwoLiveAndTwoDeadInputs_Test>,
                >(TestFactoryImpl::<
                    DeadCodeEliminationTest_MergeWithTwoLiveAndTwoDeadInputs_Test,
                >::internal_new_bb61b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTest_MergeWithTwoLiveAndTwoDeadInputs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeadCodeEliminationTest::dtor(this as *mut DeadCodeEliminationTest); }
}

// -----------------------------------------------------------------------------
// Loop

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_LoopWithDeadFirstInput_Test {
    pub base: DeadCodeEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_LoopWithDeadFirstInput_Test_vtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTest_LoopWithDeadFirstInput_Test),
    pub delete: unsafe fn(*mut DeadCodeEliminationTest_LoopWithDeadFirstInput_Test),
    pub SetUp: unsafe fn(*mut DeadCodeEliminationTest_LoopWithDeadFirstInput_Test),
    pub TearDown: unsafe fn(*mut DeadCodeEliminationTest_LoopWithDeadFirstInput_Test),
    pub TestBody: unsafe fn(*mut DeadCodeEliminationTest_LoopWithDeadFirstInput_Test),
    pub Setup:
        unsafe fn(*mut DeadCodeEliminationTest_LoopWithDeadFirstInput_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeadCodeEliminationTest_LoopWithDeadFirstInput_Test_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTest_LoopWithDeadFirstInput_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTest_LoopWithDeadFirstInput_Test_vtable {
        destroy: DeadCodeEliminationTest_LoopWithDeadFirstInput_Test::dtor,
        delete: |p0| unsafe {
            DeadCodeEliminationTest_LoopWithDeadFirstInput_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeadCodeEliminationTest_LoopWithDeadFirstInput_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeadCodeEliminationTest_LoopWithDeadFirstInput_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeadCodeEliminationTest::ctor(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DeadCodeEliminationTest_LoopWithDeadFirstInput_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Loop
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(inputs, [*mut Node; (kMaxInputs + 1) as usize]);
        let mut input_count_i: i32 = 1;
        while input_count_i <= kMaxInputs - 1 {
            let mut input_count_done = false;
            while !input_count_done {
                let input_count = input_count_i;
                while !input_count_done {
                    {
                        rt::local!(gtest_trace_239, ScopedTrace);
                        {
                            rt::temp!(t_1, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_239,
                                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                                239,
                                Message::op_shl_i32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<12>(
                                            {
                                                Message::ctor(t_1.p());
                                                t_1.live()
                                            },
                                            c"input_count".as_ptr() as *const [i8; 12],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    input_count,
                                ),
                            );
                        }
                        let _gtest_trace_239 = rt::guard(gtest_trace_239);
                        while !input_count_done {
                            (*inputs)[0] = TFGraph::NewNode(
                                GraphTest::graph(this as *mut GraphTest),
                                CommonOperatorBuilder::Dead(GraphTest::common(this as *mut GraphTest)),
                            );
                            for i in 1..input_count {
                                *(inputs as *mut *mut Node).offset(i as isize) =
                                    TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                            }
                            let r = DeadCodeEliminationTest::Reduce(
                                this as *mut DeadCodeEliminationTest,
                                TFGraph::NewNode_i32(
                                    GraphTest::graph(this as *mut GraphTest),
                                    CommonOperatorBuilder::Loop(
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
                                let mut gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                    expected_result: true,
                                };
                                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t_2, Message);
                                        rt::temp!(t_5, basic_string<i8>);
                                        rt::temp!(t_4, AssertHelper);
                                        Message::ctor(t_2.p());
                                        let a_3 = t_2.live() as *const Message;
                                        AssertHelper::ctor_string_view(
                                            t_4.p(),
                                            TestPartResult::kFatalFailure,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_:
                                                    c"../../test/unittests/compiler/dead-code-elimination-unittest.cc"
                                                        .as_ptr(),
                                                __size_: 63,
                                                _of: std::marker::PhantomData,
                                            },
                                            246,
                                            <basic_string<i8>>::to_string_view({
                                                GetBoolAssertionFailureMessage(
                                                    t_5.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"r.Changed()".as_ptr(),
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
                                {
                                    rt::temp!(t_7, Matcher<*mut Node>);
                                    rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                    MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                                        IsDead(t_7.p());
                                        t_7.live()
                                    });
                                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"r.replacement()".as_ptr(), &r.replacement());
                                }
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_8, Message);
                                        rt::temp!(t_10, AssertHelper);
                                        Message::ctor(t_8.p());
                                        let a_9 = t_8.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_10.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                                            247,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_10.live(), a_9);
                                    }
                                }
                            }
                            input_count_done = true;
                        }
                    }
                }
            }
            input_count_i = input_count_i.wrapping_add(1);
        }
    }
}

pub static DeadCodeEliminationTest_LoopWithDeadFirstInput_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeadCodeEliminationTest_LoopWithDeadFirstInput_Test_test_info_() {
    *DeadCodeEliminationTest_LoopWithDeadFirstInput_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6ae3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoopWithDeadFirstInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_DeadCodeEliminationTest(),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                237,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                237,
            ),
            unique_ptr_6ae3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeadCodeEliminationTest_LoopWithDeadFirstInput_Test>>(
                    TestFactoryImpl::<DeadCodeEliminationTest_LoopWithDeadFirstInput_Test>::internal_new_55aee(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTest_LoopWithDeadFirstInput_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeadCodeEliminationTest::dtor(this as *mut DeadCodeEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_LoopWithOnlyDeadInputs_Test {
    pub base: DeadCodeEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_LoopWithOnlyDeadInputs_Test_vtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTest_LoopWithOnlyDeadInputs_Test),
    pub delete: unsafe fn(*mut DeadCodeEliminationTest_LoopWithOnlyDeadInputs_Test),
    pub SetUp: unsafe fn(*mut DeadCodeEliminationTest_LoopWithOnlyDeadInputs_Test),
    pub TearDown: unsafe fn(*mut DeadCodeEliminationTest_LoopWithOnlyDeadInputs_Test),
    pub TestBody: unsafe fn(*mut DeadCodeEliminationTest_LoopWithOnlyDeadInputs_Test),
    pub Setup:
        unsafe fn(*mut DeadCodeEliminationTest_LoopWithOnlyDeadInputs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeadCodeEliminationTest_LoopWithOnlyDeadInputs_Test_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTest_LoopWithOnlyDeadInputs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTest_LoopWithOnlyDeadInputs_Test_vtable {
        destroy: DeadCodeEliminationTest_LoopWithOnlyDeadInputs_Test::dtor,
        delete: |p0| unsafe {
            DeadCodeEliminationTest_LoopWithOnlyDeadInputs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeadCodeEliminationTest_LoopWithOnlyDeadInputs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeadCodeEliminationTest_LoopWithOnlyDeadInputs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeadCodeEliminationTest::ctor(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DeadCodeEliminationTest_LoopWithOnlyDeadInputs_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(inputs, [*mut Node; (kMaxInputs + 1) as usize]);
        let mut input_count_i: i32 = 1;
        while input_count_i <= kMaxInputs - 1 {
            let mut input_count_done = false;
            while !input_count_done {
                let input_count = input_count_i;
                while !input_count_done {
                    {
                        rt::local!(gtest_trace_254, ScopedTrace);
                        {
                            rt::temp!(t_1, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_254,
                                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                                254,
                                Message::op_shl_i32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<12>(
                                            {
                                                Message::ctor(t_1.p());
                                                t_1.live()
                                            },
                                            c"input_count".as_ptr() as *const [i8; 12],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    input_count,
                                ),
                            );
                        }
                        let _gtest_trace_254 = rt::guard(gtest_trace_254);
                        while !input_count_done {
                            for i in 0..input_count {
                                *(inputs as *mut *mut Node).offset(i as isize) = TFGraph::NewNode(
                                    GraphTest::graph(this as *mut GraphTest),
                                    CommonOperatorBuilder::Dead(GraphTest::common(this as *mut GraphTest)),
                                );
                            }
                            let r = DeadCodeEliminationTest::Reduce(
                                this as *mut DeadCodeEliminationTest,
                                TFGraph::NewNode_i32(
                                    GraphTest::graph(this as *mut GraphTest),
                                    CommonOperatorBuilder::Loop(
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
                                let mut gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                    expected_result: true,
                                };
                                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t_2, Message);
                                        rt::temp!(t_5, basic_string<i8>);
                                        rt::temp!(t_4, AssertHelper);
                                        Message::ctor(t_2.p());
                                        let a_3 = t_2.live() as *const Message;
                                        AssertHelper::ctor_string_view(
                                            t_4.p(),
                                            TestPartResult::kFatalFailure,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_:
                                                    c"../../test/unittests/compiler/dead-code-elimination-unittest.cc"
                                                        .as_ptr(),
                                                __size_: 63,
                                                _of: std::marker::PhantomData,
                                            },
                                            260,
                                            <basic_string<i8>>::to_string_view({
                                                GetBoolAssertionFailureMessage(
                                                    t_5.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"r.Changed()".as_ptr(),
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
                                {
                                    rt::temp!(t_7, Matcher<*mut Node>);
                                    rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                    MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                                        IsDead(t_7.p());
                                        t_7.live()
                                    });
                                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"r.replacement()".as_ptr(), &r.replacement());
                                }
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_8, Message);
                                        rt::temp!(t_10, AssertHelper);
                                        Message::ctor(t_8.p());
                                        let a_9 = t_8.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_10.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                                            261,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_10.live(), a_9);
                                    }
                                }
                            }
                            input_count_done = true;
                        }
                    }
                }
            }
            input_count_i = input_count_i.wrapping_add(1);
        }
    }
}

pub static DeadCodeEliminationTest_LoopWithOnlyDeadInputs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeadCodeEliminationTest_LoopWithOnlyDeadInputs_Test_test_info_() {
    *DeadCodeEliminationTest_LoopWithOnlyDeadInputs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d986);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoopWithOnlyDeadInputs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_DeadCodeEliminationTest(),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                252,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                252,
            ),
            unique_ptr_d986::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeadCodeEliminationTest_LoopWithOnlyDeadInputs_Test>>(
                    TestFactoryImpl::<DeadCodeEliminationTest_LoopWithOnlyDeadInputs_Test>::internal_new_bde38(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTest_LoopWithOnlyDeadInputs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeadCodeEliminationTest::dtor(this as *mut DeadCodeEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_LoopWithOneLiveAndOneDeadInput_Test {
    pub base: DeadCodeEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_LoopWithOneLiveAndOneDeadInput_Test_vtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTest_LoopWithOneLiveAndOneDeadInput_Test),
    pub delete: unsafe fn(*mut DeadCodeEliminationTest_LoopWithOneLiveAndOneDeadInput_Test),
    pub SetUp: unsafe fn(*mut DeadCodeEliminationTest_LoopWithOneLiveAndOneDeadInput_Test),
    pub TearDown: unsafe fn(*mut DeadCodeEliminationTest_LoopWithOneLiveAndOneDeadInput_Test),
    pub TestBody: unsafe fn(*mut DeadCodeEliminationTest_LoopWithOneLiveAndOneDeadInput_Test),
    pub Setup: unsafe fn(
        *mut DeadCodeEliminationTest_LoopWithOneLiveAndOneDeadInput_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeadCodeEliminationTest_LoopWithOneLiveAndOneDeadInput_Test_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTest_LoopWithOneLiveAndOneDeadInput_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTest_LoopWithOneLiveAndOneDeadInput_Test_vtable {
        destroy: DeadCodeEliminationTest_LoopWithOneLiveAndOneDeadInput_Test::dtor,
        delete: |p0| unsafe {
            DeadCodeEliminationTest_LoopWithOneLiveAndOneDeadInput_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeadCodeEliminationTest_LoopWithOneLiveAndOneDeadInput_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeadCodeEliminationTest_LoopWithOneLiveAndOneDeadInput_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeadCodeEliminationTest::ctor(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DeadCodeEliminationTest_LoopWithOneLiveAndOneDeadInput_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let v0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let v1 = GraphTest::Parameter(this as *mut GraphTest, 1);
        let c0 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            kOp0.p(),
            v0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let c1 = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Dead(GraphTest::common(this as *mut GraphTest)),
        );
        let e0 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            kOp0.p(),
            v0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            c0,
        );
        let e1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            kOp0.p(),
            v1,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            c1,
        );
        let loop_ = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Loop(GraphTest::common(this as *mut GraphTest), 2, &FeedbackSource::new()),
            c0,
            c1,
        );
        let phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Phi(GraphTest::common(this as *mut GraphTest), machine_representation::kTagged, 2),
            v0,
            v1,
            loop_,
        );
        let ephi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::EffectPhi(GraphTest::common(this as *mut GraphTest), 2),
            e0,
            e1,
            loop_,
        );
        let terminate = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Terminate(GraphTest::common(this as *mut GraphTest)),
            ephi,
            loop_,
        );
        rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
        StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
        let _editor = rt::guard(editor);
        {
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_3, Matcher<*mut Node>);
            rt::temp!(t_1, MockSpec<tuple_Matcher_Node_ptr_829d>);
            MockAdvancedReducerEditor::gmock_Replace(
                t_1.p(),
                editor as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_2.p(), phi);
                    t_2.live()
                },
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_3.p(), v0);
                    t_3.live()
                },
            );
            MockSpec::<tuple_Matcher_Node_ptr_829d>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_a18a4(
                MockSpec::<tuple_Matcher_Node_ptr_829d>::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                280,
                c"editor".as_ptr(),
                c"Replace(phi, v0)".as_ptr(),
            );
        }
        {
            rt::temp!(t_6, Matcher<*mut Node>);
            rt::temp!(t_7, Matcher<*mut Node>);
            rt::temp!(t_5, MockSpec<tuple_Matcher_Node_ptr_829d>);
            MockAdvancedReducerEditor::gmock_Replace(
                t_5.p(),
                editor as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_6.p(), ephi);
                    t_6.live()
                },
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_7.p(), e0);
                    t_7.live()
                },
            );
            MockSpec::<tuple_Matcher_Node_ptr_829d>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_a18a4(
                MockSpec::<tuple_Matcher_Node_ptr_829d>::call(
                    t_5.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                281,
                c"editor".as_ptr(),
                c"Replace(ephi, e0)".as_ptr(),
            );
        }
        {
            rt::temp!(t_10, Matcher<*mut Node>);
            rt::temp!(t_11, Matcher<*mut Node>);
            rt::temp!(t_9, MockSpec<tuple_Matcher_Node_ptr_829d>);
            MockAdvancedReducerEditor::gmock_Replace(
                t_9.p(),
                editor as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_10.p(), terminate);
                    t_10.live()
                },
                {
                    IsDead(t_11.p());
                    t_11.live()
                },
            );
            MockSpec::<tuple_Matcher_Node_ptr_829d>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_a18a4(
                MockSpec::<tuple_Matcher_Node_ptr_829d>::call(
                    t_9.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                282,
                c"editor".as_ptr(),
                c"Replace(terminate, IsDead())".as_ptr(),
            );
        }
        let r = DeadCodeEliminationTest::Reduce_Editor_ptr(
            this as *mut DeadCodeEliminationTest,
            editor as *mut AdvancedReducer_Editor,
            loop_,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        284,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"c0".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const c0,
                &r.replacement(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        285,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
    }
}

pub static DeadCodeEliminationTest_LoopWithOneLiveAndOneDeadInput_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DeadCodeEliminationTest_LoopWithOneLiveAndOneDeadInput_Test_test_info_() {
    *DeadCodeEliminationTest_LoopWithOneLiveAndOneDeadInput_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1a0f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoopWithOneLiveAndOneDeadInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_DeadCodeEliminationTest(),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                266,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                266,
            ),
            unique_ptr_1a0f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DeadCodeEliminationTest_LoopWithOneLiveAndOneDeadInput_Test>,
                >(TestFactoryImpl::<
                    DeadCodeEliminationTest_LoopWithOneLiveAndOneDeadInput_Test,
                >::internal_new_f47ae());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTest_LoopWithOneLiveAndOneDeadInput_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeadCodeEliminationTest::dtor(this as *mut DeadCodeEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_LoopWithTwoLiveAndTwoDeadInputs_Test {
    pub base: DeadCodeEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_LoopWithTwoLiveAndTwoDeadInputs_Test_vtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTest_LoopWithTwoLiveAndTwoDeadInputs_Test),
    pub delete: unsafe fn(*mut DeadCodeEliminationTest_LoopWithTwoLiveAndTwoDeadInputs_Test),
    pub SetUp: unsafe fn(*mut DeadCodeEliminationTest_LoopWithTwoLiveAndTwoDeadInputs_Test),
    pub TearDown: unsafe fn(*mut DeadCodeEliminationTest_LoopWithTwoLiveAndTwoDeadInputs_Test),
    pub TestBody: unsafe fn(*mut DeadCodeEliminationTest_LoopWithTwoLiveAndTwoDeadInputs_Test),
    pub Setup: unsafe fn(
        *mut DeadCodeEliminationTest_LoopWithTwoLiveAndTwoDeadInputs_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeadCodeEliminationTest_LoopWithTwoLiveAndTwoDeadInputs_Test_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTest_LoopWithTwoLiveAndTwoDeadInputs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTest_LoopWithTwoLiveAndTwoDeadInputs_Test_vtable {
        destroy: DeadCodeEliminationTest_LoopWithTwoLiveAndTwoDeadInputs_Test::dtor,
        delete: |p0| unsafe {
            DeadCodeEliminationTest_LoopWithTwoLiveAndTwoDeadInputs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeadCodeEliminationTest_LoopWithTwoLiveAndTwoDeadInputs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeadCodeEliminationTest_LoopWithTwoLiveAndTwoDeadInputs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeadCodeEliminationTest::ctor(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DeadCodeEliminationTest_LoopWithTwoLiveAndTwoDeadInputs_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let v0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let v1 = GraphTest::Parameter(this as *mut GraphTest, 1);
        let v2 = GraphTest::Parameter(this as *mut GraphTest, 2);
        let v3 = GraphTest::Parameter(this as *mut GraphTest, 3);
        let c0 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            kOp0.p(),
            v0,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let c1 = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Dead(GraphTest::common(this as *mut GraphTest)),
        );
        let c2 = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Dead(GraphTest::common(this as *mut GraphTest)),
        );
        let c3 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            kOp0.p(),
            v3,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            c0,
        );
        let e0 = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let e1 =
            TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), kOp0.p(), v1, e0, c0);
        let e2 =
            TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(GraphTest::graph(this as *mut GraphTest), kOp0.p(), v2, e1, c0);
        let e3 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            kOp0.p(),
            v3,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            c3,
        );
        let loop_ = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Loop(GraphTest::common(this as *mut GraphTest), 4, &FeedbackSource::new()),
            c0,
            c1,
            c2,
            c3,
        );
        let phi = TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Phi(GraphTest::common(this as *mut GraphTest), machine_representation::kTagged, 4),
            v0,
            v1,
            v2,
            v3,
            loop_,
        );
        let ephi = TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::EffectPhi(GraphTest::common(this as *mut GraphTest), 4),
            e0,
            e1,
            e2,
            e3,
            loop_,
        );
        rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
        StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
        let _editor = rt::guard(editor);
        {
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_1, internal_MockSpec_fn_af0de);
            MockAdvancedReducerEditor::gmock_Revisit(t_1.p(), editor as *mut MockAdvancedReducerEditor, {
                <Matcher<*mut Node>>::ctor_Node_ptr(t_2.p(), phi);
                t_2.live()
            });
            internal_MockSpec_fn_af0de::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_97a2a(
                internal_MockSpec_fn_af0de::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                309,
                c"editor".as_ptr(),
                c"Revisit(phi)".as_ptr(),
            );
        }
        {
            rt::temp!(t_5, Matcher<*mut Node>);
            rt::temp!(t_4, internal_MockSpec_fn_af0de);
            MockAdvancedReducerEditor::gmock_Revisit(t_4.p(), editor as *mut MockAdvancedReducerEditor, {
                <Matcher<*mut Node>>::ctor_Node_ptr(t_5.p(), ephi);
                t_5.live()
            });
            internal_MockSpec_fn_af0de::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_97a2a(
                internal_MockSpec_fn_af0de::call(
                    t_4.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                310,
                c"editor".as_ptr(),
                c"Revisit(ephi)".as_ptr(),
            );
        }
        let r = DeadCodeEliminationTest::Reduce_Editor_ptr(
            this as *mut DeadCodeEliminationTest,
            editor as *mut AdvancedReducer_Editor,
            loop_,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        312,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_13, Matcher<*mut Node>);
                rt::temp!(t_14, Matcher<*mut Node>);
                rt::temp!(t_12, Matcher<*mut Node>);
                rt::temp!(t_11, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_11.p(), {
                    IsLoop(
                        t_12.p(),
                        {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_13.p(), c0);
                            t_13.live()
                        },
                        {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_14.p(), c3);
                            t_14.live()
                        },
                    );
                    t_12.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_11.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        313,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_20, Matcher<MachineRepresentation>);
                rt::temp!(t_21, Matcher<*mut Node>);
                rt::temp!(t_22, Matcher<*mut Node>);
                rt::temp!(t_23, Matcher<*mut Node>);
                rt::temp!(t_19, Matcher<*mut Node>);
                rt::temp!(t_18, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_18.p(), {
                    IsPhi(
                        t_19.p(),
                        {
                            <Matcher<MachineRepresentation>>::ctor_MachineRepresentation(
                                t_20.p(),
                                machine_representation::kTagged,
                            );
                            t_20.live()
                        },
                        {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_21.p(), v0);
                            t_21.live()
                        },
                        {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_22.p(), v3);
                            t_22.live()
                        },
                        {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_23.p(), r.replacement());
                            t_23.live()
                        },
                    );
                    t_19.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_18.live(), c"phi".as_ptr(), &raw const phi);
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        315,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_29, Matcher<*mut Node>);
                rt::temp!(t_30, Matcher<*mut Node>);
                rt::temp!(t_31, Matcher<*mut Node>);
                rt::temp!(t_28, Matcher<*mut Node>);
                rt::temp!(t_27, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_27.p(), {
                    IsEffectPhi(
                        t_28.p(),
                        {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_29.p(), e0);
                            t_29.live()
                        },
                        {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_30.p(), e3);
                            t_30.live()
                        },
                        {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_31.p(), r.replacement());
                            t_31.live()
                        },
                    );
                    t_28.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_27.live(), c"ephi".as_ptr(), &raw const ephi);
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor(
                        t_34.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        316,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
                }
            }
        }
    }
}

pub static DeadCodeEliminationTest_LoopWithTwoLiveAndTwoDeadInputs_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DeadCodeEliminationTest_LoopWithTwoLiveAndTwoDeadInputs_Test_test_info_() {
    *DeadCodeEliminationTest_LoopWithTwoLiveAndTwoDeadInputs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5dc1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoopWithTwoLiveAndTwoDeadInputs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_DeadCodeEliminationTest(),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                289,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                289,
            ),
            unique_ptr_5dc1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DeadCodeEliminationTest_LoopWithTwoLiveAndTwoDeadInputs_Test>,
                >(TestFactoryImpl::<
                    DeadCodeEliminationTest_LoopWithTwoLiveAndTwoDeadInputs_Test,
                >::internal_new_66442());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTest_LoopWithTwoLiveAndTwoDeadInputs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeadCodeEliminationTest::dtor(this as *mut DeadCodeEliminationTest); }
}

// -----------------------------------------------------------------------------
// Phi

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_PhiWithDeadControlInput_Test {
    pub base: DeadCodeEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_PhiWithDeadControlInput_Test_vtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTest_PhiWithDeadControlInput_Test),
    pub delete: unsafe fn(*mut DeadCodeEliminationTest_PhiWithDeadControlInput_Test),
    pub SetUp: unsafe fn(*mut DeadCodeEliminationTest_PhiWithDeadControlInput_Test),
    pub TearDown: unsafe fn(*mut DeadCodeEliminationTest_PhiWithDeadControlInput_Test),
    pub TestBody: unsafe fn(*mut DeadCodeEliminationTest_PhiWithDeadControlInput_Test),
    pub Setup:
        unsafe fn(*mut DeadCodeEliminationTest_PhiWithDeadControlInput_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeadCodeEliminationTest_PhiWithDeadControlInput_Test_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTest_PhiWithDeadControlInput_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTest_PhiWithDeadControlInput_Test_vtable {
        destroy: DeadCodeEliminationTest_PhiWithDeadControlInput_Test::dtor,
        delete: |p0| unsafe {
            DeadCodeEliminationTest_PhiWithDeadControlInput_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeadCodeEliminationTest_PhiWithDeadControlInput_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeadCodeEliminationTest_PhiWithDeadControlInput_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeadCodeEliminationTest::ctor(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DeadCodeEliminationTest_PhiWithDeadControlInput_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Phi
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(inputs, [*mut Node; (kMaxInputs + 1) as usize]);
        for rep in rt::values_in(kMachineRepresentations.p()) {
            let mut rep_done = false;
            while !rep_done {
                {
                    rt::local!(gtest_trace_326, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_326,
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            326,
                            Message::op_shl_MachineRepresentation(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<4>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"rep".as_ptr() as *const [i8; 4],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                rep,
                            ),
                        );
                    }
                    let _gtest_trace_326 = rt::guard(gtest_trace_326);
                    while !rep_done {
                        let mut input_count_i: i32 = 1;
                        while input_count_i <= kMaxInputs {
                            let mut input_count_done = false;
                            while !input_count_done {
                                let input_count = input_count_i;
                                while !input_count_done {
                                    {
                                        rt::local!(gtest_trace_327, ScopedTrace);
                                        {
                                            rt::temp!(t_2, Message);
                                            ScopedTrace::ctor_Message(
                                                gtest_trace_327,
                                                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc"
                                                    .as_ptr(),
                                                327,
                                                Message::op_shl_i32(
                                                    Message::op_shl_i8_array_ref::<4>(
                                                        Message::op_shl_i8_array_ref::<12>(
                                                            {
                                                                Message::ctor(t_2.p());
                                                                t_2.live()
                                                            },
                                                            c"input_count".as_ptr() as *const [i8; 12],
                                                        ),
                                                        c" = ".as_ptr() as *const [i8; 4],
                                                    ),
                                                    input_count,
                                                ),
                                            );
                                        }
                                        let _gtest_trace_327 = rt::guard(gtest_trace_327);
                                        while !input_count_done {
                                            for i in 0..input_count {
                                                *(inputs as *mut *mut Node).offset(i as isize) =
                                                    GraphTest::Parameter(this as *mut GraphTest, i);
                                            }
                                            *(inputs as *mut *mut Node).offset(input_count as isize) = TFGraph::NewNode(
                                                GraphTest::graph(this as *mut GraphTest),
                                                CommonOperatorBuilder::Dead(GraphTest::common(this as *mut GraphTest)),
                                            );
                                            let r = DeadCodeEliminationTest::Reduce(
                                                this as *mut DeadCodeEliminationTest,
                                                TFGraph::NewNode_i32(
                                                    GraphTest::graph(this as *mut GraphTest),
                                                    CommonOperatorBuilder::Phi(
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
                                                let mut gtest_are_ = AssertionResultExpectation {
                                                    assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                                    expected_result: true,
                                                };
                                                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                    {
                                                        rt::temp!(t_3, Message);
                                                        rt::temp!(t_6, basic_string<i8>);
                                                        rt::temp!(t_5, AssertHelper);
                                                        Message::ctor(t_3.p());
                                                        let a_4 = t_3.live() as *const Message;
                                                        AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(), __size_: 63, _of: std::marker::PhantomData }, 334, <basic_string<i8>>::to_string_view({
                                                            GetBoolAssertionFailureMessage(t_6.p(), &raw const gtest_are_.assertion_result, c"r.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                            t_6.live()
                                                        }));
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                    return;
                                                }
                                            }
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                {
                                                    rt::temp!(t_8, Matcher<*mut Node>);
                                                    rt::temp!(t_7, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                                    MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_7.p(), {
                                                        IsDead(t_8.p());
                                                        t_8.live()
                                                    });
                                                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_7.live(), c"r.replacement()".as_ptr(), &r.replacement());
                                                }
                                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                    {
                                                        rt::temp!(t_9, Message);
                                                        rt::temp!(t_11, AssertHelper);
                                                        Message::ctor(t_9.p());
                                                        let a_10 = t_9.live() as *const Message;
                                                        AssertHelper::ctor(t_11.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(), 335, AssertionResult::failure_message(&raw const gtest_ar));
                                                        AssertHelper::op_assign(t_11.live(), a_10);
                                                    }
                                                }
                                            }
                                            input_count_done = true;
                                        }
                                    }
                                }
                            }
                            input_count_i = input_count_i.wrapping_add(1);
                        }
                        rep_done = true;
                    }
                }
            }
        }
    }
}

pub static DeadCodeEliminationTest_PhiWithDeadControlInput_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DeadCodeEliminationTest_PhiWithDeadControlInput_Test_test_info_() {
    *DeadCodeEliminationTest_PhiWithDeadControlInput_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fb6c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PhiWithDeadControlInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_DeadCodeEliminationTest(),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                324,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                324,
            ),
            unique_ptr_fb6c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeadCodeEliminationTest_PhiWithDeadControlInput_Test>>(
                    TestFactoryImpl::<DeadCodeEliminationTest_PhiWithDeadControlInput_Test>::internal_new_c39eb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTest_PhiWithDeadControlInput_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeadCodeEliminationTest::dtor(this as *mut DeadCodeEliminationTest); }
}

// -----------------------------------------------------------------------------
// EffectPhi

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_EffectPhiWithDeadControlInput_Test {
    pub base: DeadCodeEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_EffectPhiWithDeadControlInput_Test_vtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTest_EffectPhiWithDeadControlInput_Test),
    pub delete: unsafe fn(*mut DeadCodeEliminationTest_EffectPhiWithDeadControlInput_Test),
    pub SetUp: unsafe fn(*mut DeadCodeEliminationTest_EffectPhiWithDeadControlInput_Test),
    pub TearDown: unsafe fn(*mut DeadCodeEliminationTest_EffectPhiWithDeadControlInput_Test),
    pub TestBody: unsafe fn(*mut DeadCodeEliminationTest_EffectPhiWithDeadControlInput_Test),
    pub Setup: unsafe fn(
        *mut DeadCodeEliminationTest_EffectPhiWithDeadControlInput_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeadCodeEliminationTest_EffectPhiWithDeadControlInput_Test_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTest_EffectPhiWithDeadControlInput_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTest_EffectPhiWithDeadControlInput_Test_vtable {
        destroy: DeadCodeEliminationTest_EffectPhiWithDeadControlInput_Test::dtor,
        delete: |p0| unsafe {
            DeadCodeEliminationTest_EffectPhiWithDeadControlInput_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeadCodeEliminationTest_EffectPhiWithDeadControlInput_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeadCodeEliminationTest_EffectPhiWithDeadControlInput_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeadCodeEliminationTest::ctor(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DeadCodeEliminationTest_EffectPhiWithDeadControlInput_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // EffectPhi
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(inputs, [*mut Node; (kMaxInputs + 1) as usize]);
        let mut input_count_i: i32 = 1;
        while input_count_i <= kMaxInputs {
            let mut input_count_done = false;
            while !input_count_done {
                let input_count = input_count_i;
                while !input_count_done {
                    {
                        rt::local!(gtest_trace_347, ScopedTrace);
                        {
                            rt::temp!(t_1, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_347,
                                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                                347,
                                Message::op_shl_i32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<12>(
                                            {
                                                Message::ctor(t_1.p());
                                                t_1.live()
                                            },
                                            c"input_count".as_ptr() as *const [i8; 12],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    input_count,
                                ),
                            );
                        }
                        let _gtest_trace_347 = rt::guard(gtest_trace_347);
                        while !input_count_done {
                            for i in 0..input_count {
                                *(inputs as *mut *mut Node).offset(i as isize) =
                                    TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                            }
                            *(inputs as *mut *mut Node).offset(input_count as isize) = TFGraph::NewNode(
                                GraphTest::graph(this as *mut GraphTest),
                                CommonOperatorBuilder::Dead(GraphTest::common(this as *mut GraphTest)),
                            );
                            let r = DeadCodeEliminationTest::Reduce(
                                this as *mut DeadCodeEliminationTest,
                                TFGraph::NewNode_i32(
                                    GraphTest::graph(this as *mut GraphTest),
                                    CommonOperatorBuilder::EffectPhi(
                                        GraphTest::common(this as *mut GraphTest),
                                        input_count,
                                    ),
                                    input_count.wrapping_add(1),
                                    inputs as *const *mut Node,
                                    false,
                                ),
                            );
                            {
                                let mut gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                    expected_result: true,
                                };
                                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t_2, Message);
                                        rt::temp!(t_5, basic_string<i8>);
                                        rt::temp!(t_4, AssertHelper);
                                        Message::ctor(t_2.p());
                                        let a_3 = t_2.live() as *const Message;
                                        AssertHelper::ctor_string_view(
                                            t_4.p(),
                                            TestPartResult::kFatalFailure,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_:
                                                    c"../../test/unittests/compiler/dead-code-elimination-unittest.cc"
                                                        .as_ptr(),
                                                __size_: 63,
                                                _of: std::marker::PhantomData,
                                            },
                                            354,
                                            <basic_string<i8>>::to_string_view({
                                                GetBoolAssertionFailureMessage(
                                                    t_5.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"r.Changed()".as_ptr(),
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
                                {
                                    rt::temp!(t_7, Matcher<*mut Node>);
                                    rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                    MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_6.p(), {
                                        IsDead(t_7.p());
                                        t_7.live()
                                    });
                                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_6.live(), c"r.replacement()".as_ptr(), &r.replacement());
                                }
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_8, Message);
                                        rt::temp!(t_10, AssertHelper);
                                        Message::ctor(t_8.p());
                                        let a_9 = t_8.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_10.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                                            355,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_10.live(), a_9);
                                    }
                                }
                            }
                            input_count_done = true;
                        }
                    }
                }
            }
            input_count_i = input_count_i.wrapping_add(1);
        }
    }
}

pub static DeadCodeEliminationTest_EffectPhiWithDeadControlInput_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DeadCodeEliminationTest_EffectPhiWithDeadControlInput_Test_test_info_() {
    *DeadCodeEliminationTest_EffectPhiWithDeadControlInput_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bb11);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EffectPhiWithDeadControlInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_DeadCodeEliminationTest(),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                345,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                345,
            ),
            unique_ptr_bb11::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DeadCodeEliminationTest_EffectPhiWithDeadControlInput_Test>,
                >(TestFactoryImpl::<
                    DeadCodeEliminationTest_EffectPhiWithDeadControlInput_Test,
                >::internal_new_be1e6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTest_EffectPhiWithDeadControlInput_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeadCodeEliminationTest::dtor(this as *mut DeadCodeEliminationTest); }
}

// -----------------------------------------------------------------------------
// Terminate

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_TerminateWithDeadControlInput_Test {
    pub base: DeadCodeEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTest_TerminateWithDeadControlInput_Test_vtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTest_TerminateWithDeadControlInput_Test),
    pub delete: unsafe fn(*mut DeadCodeEliminationTest_TerminateWithDeadControlInput_Test),
    pub SetUp: unsafe fn(*mut DeadCodeEliminationTest_TerminateWithDeadControlInput_Test),
    pub TearDown: unsafe fn(*mut DeadCodeEliminationTest_TerminateWithDeadControlInput_Test),
    pub TestBody: unsafe fn(*mut DeadCodeEliminationTest_TerminateWithDeadControlInput_Test),
    pub Setup: unsafe fn(
        *mut DeadCodeEliminationTest_TerminateWithDeadControlInput_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeadCodeEliminationTest_TerminateWithDeadControlInput_Test_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTest_TerminateWithDeadControlInput_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadCodeEliminationTest_TerminateWithDeadControlInput_Test_vtable {
        destroy: DeadCodeEliminationTest_TerminateWithDeadControlInput_Test::dtor,
        delete: |p0| unsafe {
            DeadCodeEliminationTest_TerminateWithDeadControlInput_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeadCodeEliminationTest_TerminateWithDeadControlInput_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeadCodeEliminationTest_TerminateWithDeadControlInput_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeadCodeEliminationTest::ctor(this as *mut DeadCodeEliminationTest, 4);
        *(this as *mut *const rt::Table) =
            &raw const DeadCodeEliminationTest_TerminateWithDeadControlInput_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Terminate
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let r = DeadCodeEliminationTest::Reduce(
            this as *mut DeadCodeEliminationTest,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Terminate(GraphTest::common(this as *mut GraphTest)),
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
                TFGraph::NewNode(
                    GraphTest::graph(this as *mut GraphTest),
                    CommonOperatorBuilder::Dead(GraphTest::common(this as *mut GraphTest)),
                ),
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        368,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
            {
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                    IsDead(t_6.p());
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static DeadCodeEliminationTest_TerminateWithDeadControlInput_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DeadCodeEliminationTest_TerminateWithDeadControlInput_Test_test_info_() {
    *DeadCodeEliminationTest_TerminateWithDeadControlInput_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7362);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DeadCodeEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateWithDeadControlInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_DeadCodeEliminationTest(),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                364,
            ),
            SuiteApiResolver::<DeadCodeEliminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".as_ptr(),
                364,
            ),
            unique_ptr_7362::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DeadCodeEliminationTest_TerminateWithDeadControlInput_Test>,
                >(TestFactoryImpl::<
                    DeadCodeEliminationTest_TerminateWithDeadControlInput_Test,
                >::internal_new_030ce());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeadCodeEliminationTest_TerminateWithDeadControlInput_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeadCodeEliminationTest::dtor(this as *mut DeadCodeEliminationTest); }
}
