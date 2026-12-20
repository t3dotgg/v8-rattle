// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/common-operator-reducer-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_23ae_923ae, __Cr_unique_ptr_2b6f_e2b6f, __Cr_unique_ptr_4fcf_64fcf, __Cr_unique_ptr_84c8_f84c8,
    __Cr_unique_ptr_978a_1978a, make_unique_T_712, unique_ptr_01a1, unique_ptr_0c57, unique_ptr_21cc, unique_ptr_3b11,
    unique_ptr_480b, unique_ptr_49bb, unique_ptr_500a, unique_ptr_54a7, unique_ptr_6d28, unique_ptr_7c6f,
    unique_ptr_7f84, unique_ptr_86a8, unique_ptr_966a, unique_ptr_98a7, unique_ptr_9be4, unique_ptr_a06c,
    unique_ptr_ab38, unique_ptr_c0ad, unique_ptr_c709, unique_ptr_e72a, unique_ptr_e776,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::tuple_Matcher_Node_ptr_829d;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::Flags;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, machine_representation};
use crate::src::common::globals::{BranchHint, branch_hint};
use crate::src::compiler::common_operator::{
    BranchHintOf, BranchSemantics, CommonOperatorBuilder, NegateBranchHint, branch_semantics,
};
use crate::src::compiler::common_operator_reducer::CommonOperatorReducer;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_reducer::{AdvancedReducer_Editor, Reduction};
use crate::src::compiler::machine_operator::{
    MachineOperatorBuilder, MachineOperatorBuilder_AlignmentRequirements, MachineOperatorBuilder_Flag,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::test_::unittests::compiler::graph_reducer_unittest::MockAdvancedReducerEditor;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::{
    IsBranch, IsDead, IsEnd_Matcher_Node_ptr_ref_Matcher_Node_ptr_ref_Match, IsFloat32Abs, IsFloat64Abs, IsIfFalse,
    IsIfTrue, IsReturn,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::MakePredicateFormatterFromMatcher_Matcher_Node_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_CommonOperatorReducerTest;
use crate::test_::unittests::test_utils::TestWithNativeContextAndZone;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_nice_strict::StrictMock;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    MockSpec, internal_MockSpec_fn_af0de, internal_TypedExpectation_fn_466db,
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
pub struct CommonOperatorReducerTest {
    pub base: GraphTest,
    pub machine_: MachineOperatorBuilder,
    pub simplified_: SimplifiedOperatorBuilder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest),
    pub Setup: unsafe fn(*mut CommonOperatorReducerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_VTABLE: rt::Const<(rt::VTable<CommonOperatorReducerTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CommonOperatorReducerTest_vtable {
            destroy: CommonOperatorReducerTest::dtor,
            delete: |p0| unsafe {
                CommonOperatorReducerTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CommonOperatorReducerTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, num_parameters: i32) {
        GraphTest::ctor(this as *mut GraphTest, num_parameters);
        *(this as *mut *const rt::Table) = &raw const CommonOperatorReducerTest_VTABLE.0.0.slots as *const rt::Table;
        MachineOperatorBuilder::ctor(
            &raw mut (*this).machine_,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        SimplifiedOperatorBuilder::ctor(
            &raw mut (*this).simplified_,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphTest::dtor(this as *mut GraphTest); }

    #[inline]
    pub unsafe fn Reduce_Editor_ptr(
        this: *mut Self,
        editor: *mut AdvancedReducer_Editor,
        node: *mut Node,
        branch_semantics: BranchSemantics,
        flags: EnumSet<MachineOperatorBuilder_Flag, usize>,
    ) -> Reduction {
        rt::local!(machine, MachineOperatorBuilder);
        MachineOperatorBuilder::ctor(
            machine,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            MachineType::PointerRepresentation(),
            flags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        rt::local!(reducer, CommonOperatorReducer);
        CommonOperatorReducer::ctor(
            reducer,
            editor,
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::broker(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            machine,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            branch_semantics,
        );
        CommonOperatorReducer::Reduce(reducer, node)
    }

    #[inline]
    pub unsafe fn Reduce(
        this: *mut Self,
        node: *mut Node,
        branch_semantics: BranchSemantics,
        flags: EnumSet<MachineOperatorBuilder_Flag, usize>,
    ) -> Reduction {
        rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
        StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
        let _editor = rt::guard(editor);
        Self::Reduce_Editor_ptr(this, editor as *mut AdvancedReducer_Editor, node, branch_semantics, flags)
    }

    #[inline]
    pub unsafe fn machine(this: *mut Self) -> *mut MachineOperatorBuilder { &raw mut (*this).machine_ }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder { &raw mut (*this).simplified_ }
}

pub static kBranchHints: rt::Const<[BranchHint; 3]> =
    rt::Const::new([branch_hint::kNone, branch_hint::kFalse, branch_hint::kTrue]);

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

pub static kOp0: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_kOp0() {
    Operator::ctor(
        kOp0.start(),
        0,
        <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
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
pub struct CommonOperatorReducerTest_BranchWithInt32ZeroConstant_Test {
    pub base: CommonOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_BranchWithInt32ZeroConstant_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest_BranchWithInt32ZeroConstant_Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest_BranchWithInt32ZeroConstant_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest_BranchWithInt32ZeroConstant_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest_BranchWithInt32ZeroConstant_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest_BranchWithInt32ZeroConstant_Test),
    pub Setup: unsafe fn(
        *mut CommonOperatorReducerTest_BranchWithInt32ZeroConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_BranchWithInt32ZeroConstant_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTest_BranchWithInt32ZeroConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTest_BranchWithInt32ZeroConstant_Test_vtable {
        destroy: CommonOperatorReducerTest_BranchWithInt32ZeroConstant_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorReducerTest_BranchWithInt32ZeroConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorReducerTest_BranchWithInt32ZeroConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorReducerTest_BranchWithInt32ZeroConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorReducerTest::ctor(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorReducerTest_BranchWithInt32ZeroConstant_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Branch
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for hint in rt::values_in(kBranchHints.p()) {
            let mut hint_done = false;
            while !hint_done {
                {
                    rt::local!(gtest_trace_79, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_79,
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            79,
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
                    let _gtest_trace_79 = rt::guard(gtest_trace_79);
                    while !hint_done {
                        {
                            let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                            let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                                GraphTest::graph(this as *mut GraphTest),
                                CommonOperatorBuilder::Branch(
                                    GraphTest::common(this as *mut GraphTest),
                                    hint,
                                    branch_semantics::kUnspecified,
                                ),
                                GraphTest::Int32Constant(this as *mut GraphTest, 0),
                                control,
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
                            rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
                            StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
                            let _editor = rt::guard(editor);
                            {
                                rt::temp!(t_3, Matcher<*mut Node>);
                                rt::temp!(t_4, Matcher<*mut Node>);
                                rt::temp!(t_2, MockSpec<tuple_Matcher_Node_ptr_829d>);
                                MockAdvancedReducerEditor::gmock_Replace(
                                    t_2.p(),
                                    editor as *mut MockAdvancedReducerEditor,
                                    {
                                        <Matcher<*mut Node>>::ctor_Node_ptr(t_3.p(), if_true);
                                        t_3.live()
                                    },
                                    {
                                        IsDead(t_4.p());
                                        t_4.live()
                                    },
                                );
                                MockSpec::<tuple_Matcher_Node_ptr_829d>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_a18a4(MockSpec::<tuple_Matcher_Node_ptr_829d>::call(t_2.live(), WithoutMatchers::Get(), std::ptr::null_mut::<rt::c_void>()), c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(), 86, c"editor".as_ptr(), c"Replace(if_true, IsDead())".as_ptr());
                            }
                            {
                                rt::temp!(t_7, Matcher<*mut Node>);
                                rt::temp!(t_8, Matcher<*mut Node>);
                                rt::temp!(t_6, MockSpec<tuple_Matcher_Node_ptr_829d>);
                                MockAdvancedReducerEditor::gmock_Replace(
                                    t_6.p(),
                                    editor as *mut MockAdvancedReducerEditor,
                                    {
                                        <Matcher<*mut Node>>::ctor_Node_ptr(t_7.p(), if_false);
                                        t_7.live()
                                    },
                                    {
                                        <Matcher<*mut Node>>::ctor_Node_ptr(t_8.p(), control);
                                        t_8.live()
                                    },
                                );
                                MockSpec::<tuple_Matcher_Node_ptr_829d>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_a18a4(MockSpec::<tuple_Matcher_Node_ptr_829d>::call(t_6.live(), WithoutMatchers::Get(), std::ptr::null_mut::<rt::c_void>()), c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(), 87, c"editor".as_ptr(), c"Replace(if_false, control)".as_ptr());
                            }
                            let r = CommonOperatorReducerTest::Reduce_Editor_ptr(
                                this as *mut CommonOperatorReducerTest,
                                editor as *mut AdvancedReducer_Editor,
                                branch,
                                branch_semantics::kMachine,
                                MachineOperatorBuilder::kNoFlags,
                            );
                            {
                                let mut gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                    expected_result: true,
                                };
                                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t_10, Message);
                                        rt::temp!(t_13, basic_string<i8>);
                                        rt::temp!(t_12, AssertHelper);
                                        Message::ctor(t_10.p());
                                        let a_11 = t_10.live() as *const Message;
                                        AssertHelper::ctor_string_view(
                                            t_12.p(),
                                            TestPartResult::kFatalFailure,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_:
                                                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc"
                                                        .as_ptr(),
                                                __size_: 65,
                                                _of: std::marker::PhantomData,
                                            },
                                            89,
                                            <basic_string<i8>>::to_string_view({
                                                GetBoolAssertionFailureMessage(
                                                    t_13.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"r.Changed()".as_ptr(),
                                                    c"false".as_ptr(),
                                                    c"true".as_ptr(),
                                                );
                                                t_13.live()
                                            }),
                                        );
                                        AssertHelper::op_assign(t_12.live(), a_11);
                                    }
                                    return;
                                }
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                {
                                    rt::temp!(t_15, Matcher<*mut Node>);
                                    rt::temp!(t_14, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                    MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                                        IsDead(t_15.p());
                                        t_15.live()
                                    });
                                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"r.replacement()".as_ptr(), &r.replacement());
                                }
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_16, Message);
                                        rt::temp!(t_18, AssertHelper);
                                        Message::ctor(t_16.p());
                                        let a_17 = t_16.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_18.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc"
                                                .as_ptr(),
                                            90,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_18.live(), a_17);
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

pub static CommonOperatorReducerTest_BranchWithInt32ZeroConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CommonOperatorReducerTest_BranchWithInt32ZeroConstant_Test_test_info_() {
    *CommonOperatorReducerTest_BranchWithInt32ZeroConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_978a_1978a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchWithInt32ZeroConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorReducerTest(),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                78,
            ),
            __Cr_unique_ptr_978a_1978a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CommonOperatorReducerTest_BranchWithInt32ZeroConstant_Test>,
                >(TestFactoryImpl::<
                    CommonOperatorReducerTest_BranchWithInt32ZeroConstant_Test,
                >::internal_new_89f47());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTest_BranchWithInt32ZeroConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorReducerTest::dtor(this as *mut CommonOperatorReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_BranchWithInt32OneConstant_Test {
    pub base: CommonOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_BranchWithInt32OneConstant_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest_BranchWithInt32OneConstant_Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest_BranchWithInt32OneConstant_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest_BranchWithInt32OneConstant_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest_BranchWithInt32OneConstant_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest_BranchWithInt32OneConstant_Test),
    pub Setup: unsafe fn(
        *mut CommonOperatorReducerTest_BranchWithInt32OneConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_BranchWithInt32OneConstant_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTest_BranchWithInt32OneConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTest_BranchWithInt32OneConstant_Test_vtable {
        destroy: CommonOperatorReducerTest_BranchWithInt32OneConstant_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorReducerTest_BranchWithInt32OneConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorReducerTest_BranchWithInt32OneConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorReducerTest_BranchWithInt32OneConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorReducerTest::ctor(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorReducerTest_BranchWithInt32OneConstant_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for hint in rt::values_in(kBranchHints.p()) {
            let mut hint_done = false;
            while !hint_done {
                {
                    rt::local!(gtest_trace_96, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_96,
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            96,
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
                    let _gtest_trace_96 = rt::guard(gtest_trace_96);
                    while !hint_done {
                        {
                            let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                            let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                                GraphTest::graph(this as *mut GraphTest),
                                CommonOperatorBuilder::Branch(
                                    GraphTest::common(this as *mut GraphTest),
                                    hint,
                                    branch_semantics::kUnspecified,
                                ),
                                GraphTest::Int32Constant(this as *mut GraphTest, 1),
                                control,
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
                            rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
                            StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
                            let _editor = rt::guard(editor);
                            {
                                rt::temp!(t_3, Matcher<*mut Node>);
                                rt::temp!(t_4, Matcher<*mut Node>);
                                rt::temp!(t_2, MockSpec<tuple_Matcher_Node_ptr_829d>);
                                MockAdvancedReducerEditor::gmock_Replace(
                                    t_2.p(),
                                    editor as *mut MockAdvancedReducerEditor,
                                    {
                                        <Matcher<*mut Node>>::ctor_Node_ptr(t_3.p(), if_true);
                                        t_3.live()
                                    },
                                    {
                                        <Matcher<*mut Node>>::ctor_Node_ptr(t_4.p(), control);
                                        t_4.live()
                                    },
                                );
                                MockSpec::<tuple_Matcher_Node_ptr_829d>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_a18a4(MockSpec::<tuple_Matcher_Node_ptr_829d>::call(t_2.live(), WithoutMatchers::Get(), std::ptr::null_mut::<rt::c_void>()), c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(), 103, c"editor".as_ptr(), c"Replace(if_true, control)".as_ptr());
                            }
                            {
                                rt::temp!(t_7, Matcher<*mut Node>);
                                rt::temp!(t_8, Matcher<*mut Node>);
                                rt::temp!(t_6, MockSpec<tuple_Matcher_Node_ptr_829d>);
                                MockAdvancedReducerEditor::gmock_Replace(
                                    t_6.p(),
                                    editor as *mut MockAdvancedReducerEditor,
                                    {
                                        <Matcher<*mut Node>>::ctor_Node_ptr(t_7.p(), if_false);
                                        t_7.live()
                                    },
                                    {
                                        IsDead(t_8.p());
                                        t_8.live()
                                    },
                                );
                                MockSpec::<tuple_Matcher_Node_ptr_829d>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_a18a4(MockSpec::<tuple_Matcher_Node_ptr_829d>::call(t_6.live(), WithoutMatchers::Get(), std::ptr::null_mut::<rt::c_void>()), c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(), 104, c"editor".as_ptr(), c"Replace(if_false, IsDead())".as_ptr());
                            }
                            let r = CommonOperatorReducerTest::Reduce_Editor_ptr(
                                this as *mut CommonOperatorReducerTest,
                                editor as *mut AdvancedReducer_Editor,
                                branch,
                                branch_semantics::kMachine,
                                MachineOperatorBuilder::kNoFlags,
                            );
                            {
                                let mut gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                    expected_result: true,
                                };
                                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t_10, Message);
                                        rt::temp!(t_13, basic_string<i8>);
                                        rt::temp!(t_12, AssertHelper);
                                        Message::ctor(t_10.p());
                                        let a_11 = t_10.live() as *const Message;
                                        AssertHelper::ctor_string_view(
                                            t_12.p(),
                                            TestPartResult::kFatalFailure,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_:
                                                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc"
                                                        .as_ptr(),
                                                __size_: 65,
                                                _of: std::marker::PhantomData,
                                            },
                                            106,
                                            <basic_string<i8>>::to_string_view({
                                                GetBoolAssertionFailureMessage(
                                                    t_13.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"r.Changed()".as_ptr(),
                                                    c"false".as_ptr(),
                                                    c"true".as_ptr(),
                                                );
                                                t_13.live()
                                            }),
                                        );
                                        AssertHelper::op_assign(t_12.live(), a_11);
                                    }
                                    return;
                                }
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                {
                                    rt::temp!(t_15, Matcher<*mut Node>);
                                    rt::temp!(t_14, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                    MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                                        IsDead(t_15.p());
                                        t_15.live()
                                    });
                                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"r.replacement()".as_ptr(), &r.replacement());
                                }
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_16, Message);
                                        rt::temp!(t_18, AssertHelper);
                                        Message::ctor(t_16.p());
                                        let a_17 = t_16.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_18.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc"
                                                .as_ptr(),
                                            107,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_18.live(), a_17);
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

pub static CommonOperatorReducerTest_BranchWithInt32OneConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CommonOperatorReducerTest_BranchWithInt32OneConstant_Test_test_info_() {
    *CommonOperatorReducerTest_BranchWithInt32OneConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a06c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchWithInt32OneConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorReducerTest(),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                95,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                95,
            ),
            unique_ptr_a06c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CommonOperatorReducerTest_BranchWithInt32OneConstant_Test>,
                >(TestFactoryImpl::<
                    CommonOperatorReducerTest_BranchWithInt32OneConstant_Test,
                >::internal_new_d5f86());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTest_BranchWithInt32OneConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorReducerTest::dtor(this as *mut CommonOperatorReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_BranchWithFalseConstant_Test {
    pub base: CommonOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_BranchWithFalseConstant_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest_BranchWithFalseConstant_Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest_BranchWithFalseConstant_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest_BranchWithFalseConstant_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest_BranchWithFalseConstant_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest_BranchWithFalseConstant_Test),
    pub Setup: unsafe fn(
        *mut CommonOperatorReducerTest_BranchWithFalseConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_BranchWithFalseConstant_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTest_BranchWithFalseConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTest_BranchWithFalseConstant_Test_vtable {
        destroy: CommonOperatorReducerTest_BranchWithFalseConstant_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorReducerTest_BranchWithFalseConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorReducerTest_BranchWithFalseConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorReducerTest_BranchWithFalseConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorReducerTest::ctor(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorReducerTest_BranchWithFalseConstant_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for hint in rt::values_in(kBranchHints.p()) {
            let mut hint_done = false;
            while !hint_done {
                {
                    rt::local!(gtest_trace_113, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_113,
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            113,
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
                    let _gtest_trace_113 = rt::guard(gtest_trace_113);
                    while !hint_done {
                        {
                            let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                            let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                                GraphTest::graph(this as *mut GraphTest),
                                CommonOperatorBuilder::Branch(
                                    GraphTest::common(this as *mut GraphTest),
                                    hint,
                                    branch_semantics::kUnspecified,
                                ),
                                GraphTest::FalseConstant(this as *mut GraphTest),
                                control,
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
                            rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
                            StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
                            let _editor = rt::guard(editor);
                            {
                                rt::temp!(t_3, Matcher<*mut Node>);
                                rt::temp!(t_4, Matcher<*mut Node>);
                                rt::temp!(t_2, MockSpec<tuple_Matcher_Node_ptr_829d>);
                                MockAdvancedReducerEditor::gmock_Replace(
                                    t_2.p(),
                                    editor as *mut MockAdvancedReducerEditor,
                                    {
                                        <Matcher<*mut Node>>::ctor_Node_ptr(t_3.p(), if_true);
                                        t_3.live()
                                    },
                                    {
                                        IsDead(t_4.p());
                                        t_4.live()
                                    },
                                );
                                MockSpec::<tuple_Matcher_Node_ptr_829d>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_a18a4(MockSpec::<tuple_Matcher_Node_ptr_829d>::call(t_2.live(), WithoutMatchers::Get(), std::ptr::null_mut::<rt::c_void>()), c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(), 120, c"editor".as_ptr(), c"Replace(if_true, IsDead())".as_ptr());
                            }
                            {
                                rt::temp!(t_7, Matcher<*mut Node>);
                                rt::temp!(t_8, Matcher<*mut Node>);
                                rt::temp!(t_6, MockSpec<tuple_Matcher_Node_ptr_829d>);
                                MockAdvancedReducerEditor::gmock_Replace(
                                    t_6.p(),
                                    editor as *mut MockAdvancedReducerEditor,
                                    {
                                        <Matcher<*mut Node>>::ctor_Node_ptr(t_7.p(), if_false);
                                        t_7.live()
                                    },
                                    {
                                        <Matcher<*mut Node>>::ctor_Node_ptr(t_8.p(), control);
                                        t_8.live()
                                    },
                                );
                                MockSpec::<tuple_Matcher_Node_ptr_829d>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_a18a4(MockSpec::<tuple_Matcher_Node_ptr_829d>::call(t_6.live(), WithoutMatchers::Get(), std::ptr::null_mut::<rt::c_void>()), c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(), 121, c"editor".as_ptr(), c"Replace(if_false, control)".as_ptr());
                            }
                            let r = CommonOperatorReducerTest::Reduce_Editor_ptr(
                                this as *mut CommonOperatorReducerTest,
                                editor as *mut AdvancedReducer_Editor,
                                branch,
                                branch_semantics::kJS,
                                MachineOperatorBuilder::kNoFlags,
                            );
                            {
                                let mut gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                    expected_result: true,
                                };
                                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t_10, Message);
                                        rt::temp!(t_13, basic_string<i8>);
                                        rt::temp!(t_12, AssertHelper);
                                        Message::ctor(t_10.p());
                                        let a_11 = t_10.live() as *const Message;
                                        AssertHelper::ctor_string_view(
                                            t_12.p(),
                                            TestPartResult::kFatalFailure,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_:
                                                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc"
                                                        .as_ptr(),
                                                __size_: 65,
                                                _of: std::marker::PhantomData,
                                            },
                                            123,
                                            <basic_string<i8>>::to_string_view({
                                                GetBoolAssertionFailureMessage(
                                                    t_13.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"r.Changed()".as_ptr(),
                                                    c"false".as_ptr(),
                                                    c"true".as_ptr(),
                                                );
                                                t_13.live()
                                            }),
                                        );
                                        AssertHelper::op_assign(t_12.live(), a_11);
                                    }
                                    return;
                                }
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                {
                                    rt::temp!(t_15, Matcher<*mut Node>);
                                    rt::temp!(t_14, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                    MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                                        IsDead(t_15.p());
                                        t_15.live()
                                    });
                                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"r.replacement()".as_ptr(), &r.replacement());
                                }
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_16, Message);
                                        rt::temp!(t_18, AssertHelper);
                                        Message::ctor(t_16.p());
                                        let a_17 = t_16.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_18.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc"
                                                .as_ptr(),
                                            124,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_18.live(), a_17);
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

pub static CommonOperatorReducerTest_BranchWithFalseConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CommonOperatorReducerTest_BranchWithFalseConstant_Test_test_info_() {
    *CommonOperatorReducerTest_BranchWithFalseConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e72a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchWithFalseConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorReducerTest(),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                112,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                112,
            ),
            unique_ptr_e72a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorReducerTest_BranchWithFalseConstant_Test>>(
                    TestFactoryImpl::<CommonOperatorReducerTest_BranchWithFalseConstant_Test>::internal_new_add69(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTest_BranchWithFalseConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorReducerTest::dtor(this as *mut CommonOperatorReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_BranchWithTrueConstant_Test {
    pub base: CommonOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_BranchWithTrueConstant_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest_BranchWithTrueConstant_Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest_BranchWithTrueConstant_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest_BranchWithTrueConstant_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest_BranchWithTrueConstant_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest_BranchWithTrueConstant_Test),
    pub Setup: unsafe fn(
        *mut CommonOperatorReducerTest_BranchWithTrueConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_BranchWithTrueConstant_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTest_BranchWithTrueConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTest_BranchWithTrueConstant_Test_vtable {
        destroy: CommonOperatorReducerTest_BranchWithTrueConstant_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorReducerTest_BranchWithTrueConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorReducerTest_BranchWithTrueConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorReducerTest_BranchWithTrueConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorReducerTest::ctor(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorReducerTest_BranchWithTrueConstant_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for hint in rt::values_in(kBranchHints.p()) {
            let mut hint_done = false;
            while !hint_done {
                {
                    rt::local!(gtest_trace_130, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_130,
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            130,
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
                    let _gtest_trace_130 = rt::guard(gtest_trace_130);
                    while !hint_done {
                        {
                            let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                            let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                                GraphTest::graph(this as *mut GraphTest),
                                CommonOperatorBuilder::Branch(
                                    GraphTest::common(this as *mut GraphTest),
                                    hint,
                                    branch_semantics::kUnspecified,
                                ),
                                GraphTest::TrueConstant(this as *mut GraphTest),
                                control,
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
                            rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
                            StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
                            let _editor = rt::guard(editor);
                            {
                                rt::temp!(t_3, Matcher<*mut Node>);
                                rt::temp!(t_4, Matcher<*mut Node>);
                                rt::temp!(t_2, MockSpec<tuple_Matcher_Node_ptr_829d>);
                                MockAdvancedReducerEditor::gmock_Replace(
                                    t_2.p(),
                                    editor as *mut MockAdvancedReducerEditor,
                                    {
                                        <Matcher<*mut Node>>::ctor_Node_ptr(t_3.p(), if_true);
                                        t_3.live()
                                    },
                                    {
                                        <Matcher<*mut Node>>::ctor_Node_ptr(t_4.p(), control);
                                        t_4.live()
                                    },
                                );
                                MockSpec::<tuple_Matcher_Node_ptr_829d>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_a18a4(MockSpec::<tuple_Matcher_Node_ptr_829d>::call(t_2.live(), WithoutMatchers::Get(), std::ptr::null_mut::<rt::c_void>()), c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(), 137, c"editor".as_ptr(), c"Replace(if_true, control)".as_ptr());
                            }
                            {
                                rt::temp!(t_7, Matcher<*mut Node>);
                                rt::temp!(t_8, Matcher<*mut Node>);
                                rt::temp!(t_6, MockSpec<tuple_Matcher_Node_ptr_829d>);
                                MockAdvancedReducerEditor::gmock_Replace(
                                    t_6.p(),
                                    editor as *mut MockAdvancedReducerEditor,
                                    {
                                        <Matcher<*mut Node>>::ctor_Node_ptr(t_7.p(), if_false);
                                        t_7.live()
                                    },
                                    {
                                        IsDead(t_8.p());
                                        t_8.live()
                                    },
                                );
                                MockSpec::<tuple_Matcher_Node_ptr_829d>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_a18a4(MockSpec::<tuple_Matcher_Node_ptr_829d>::call(t_6.live(), WithoutMatchers::Get(), std::ptr::null_mut::<rt::c_void>()), c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(), 138, c"editor".as_ptr(), c"Replace(if_false, IsDead())".as_ptr());
                            }
                            let r = CommonOperatorReducerTest::Reduce_Editor_ptr(
                                this as *mut CommonOperatorReducerTest,
                                editor as *mut AdvancedReducer_Editor,
                                branch,
                                branch_semantics::kJS,
                                MachineOperatorBuilder::kNoFlags,
                            );
                            {
                                let mut gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                    expected_result: true,
                                };
                                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t_10, Message);
                                        rt::temp!(t_13, basic_string<i8>);
                                        rt::temp!(t_12, AssertHelper);
                                        Message::ctor(t_10.p());
                                        let a_11 = t_10.live() as *const Message;
                                        AssertHelper::ctor_string_view(
                                            t_12.p(),
                                            TestPartResult::kFatalFailure,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_:
                                                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc"
                                                        .as_ptr(),
                                                __size_: 65,
                                                _of: std::marker::PhantomData,
                                            },
                                            140,
                                            <basic_string<i8>>::to_string_view({
                                                GetBoolAssertionFailureMessage(
                                                    t_13.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"r.Changed()".as_ptr(),
                                                    c"false".as_ptr(),
                                                    c"true".as_ptr(),
                                                );
                                                t_13.live()
                                            }),
                                        );
                                        AssertHelper::op_assign(t_12.live(), a_11);
                                    }
                                    return;
                                }
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                {
                                    rt::temp!(t_15, Matcher<*mut Node>);
                                    rt::temp!(t_14, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                    MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_14.p(), {
                                        IsDead(t_15.p());
                                        t_15.live()
                                    });
                                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_14.live(), c"r.replacement()".as_ptr(), &r.replacement());
                                }
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_16, Message);
                                        rt::temp!(t_18, AssertHelper);
                                        Message::ctor(t_16.p());
                                        let a_17 = t_16.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_18.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc"
                                                .as_ptr(),
                                            141,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_18.live(), a_17);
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

pub static CommonOperatorReducerTest_BranchWithTrueConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CommonOperatorReducerTest_BranchWithTrueConstant_Test_test_info_() {
    *CommonOperatorReducerTest_BranchWithTrueConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7f84);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchWithTrueConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorReducerTest(),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                129,
            ),
            unique_ptr_7f84::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorReducerTest_BranchWithTrueConstant_Test>>(
                    TestFactoryImpl::<CommonOperatorReducerTest_BranchWithTrueConstant_Test>::internal_new_834ec(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTest_BranchWithTrueConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorReducerTest::dtor(this as *mut CommonOperatorReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_BranchWithBooleanNot_Test {
    pub base: CommonOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_BranchWithBooleanNot_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest_BranchWithBooleanNot_Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest_BranchWithBooleanNot_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest_BranchWithBooleanNot_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest_BranchWithBooleanNot_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest_BranchWithBooleanNot_Test),
    pub Setup:
        unsafe fn(*mut CommonOperatorReducerTest_BranchWithBooleanNot_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_BranchWithBooleanNot_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTest_BranchWithBooleanNot_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTest_BranchWithBooleanNot_Test_vtable {
        destroy: CommonOperatorReducerTest_BranchWithBooleanNot_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorReducerTest_BranchWithBooleanNot_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorReducerTest_BranchWithBooleanNot_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorReducerTest_BranchWithBooleanNot_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorReducerTest::ctor(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorReducerTest_BranchWithBooleanNot_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
        for hint in rt::values_in(kBranchHints.p()) {
            let mut hint_done = false;
            while !hint_done {
                {
                    rt::local!(gtest_trace_148, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_148,
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            148,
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
                    let _gtest_trace_148 = rt::guard(gtest_trace_148);
                    while !hint_done {
                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                        let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                            GraphTest::graph(this as *mut GraphTest),
                            CommonOperatorBuilder::Branch(
                                GraphTest::common(this as *mut GraphTest),
                                hint,
                                branch_semantics::kUnspecified,
                            ),
                            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                GraphTest::graph(this as *mut GraphTest),
                                SimplifiedOperatorBuilder::BooleanNot(CommonOperatorReducerTest::simplified(
                                    this as *mut CommonOperatorReducerTest,
                                )),
                                value,
                            ),
                            control,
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
                        let r = CommonOperatorReducerTest::Reduce(
                            this as *mut CommonOperatorReducerTest,
                            branch,
                            branch_semantics::kJS,
                            MachineOperatorBuilder::kNoFlags,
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
                                                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size_: 65,
                                            _of: std::marker::PhantomData,
                                        },
                                        156,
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
                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                &raw mut gtest_ar,
                                c"branch".as_ptr(),
                                c"r.replacement()".as_ptr(),
                                &raw const branch,
                                &r.replacement(),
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
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                        157,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_8.live(), a_7);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            {
                                rt::temp!(t_11, Matcher<*mut Node>);
                                rt::temp!(t_12, Matcher<*mut Node>);
                                rt::temp!(t_10, Matcher<*mut Node>);
                                rt::temp!(t_9, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_9.p(), {
                                    IsBranch(
                                        t_10.p(),
                                        {
                                            <Matcher<*mut Node>>::ctor_Node_ptr(t_11.p(), value);
                                            t_11.live()
                                        },
                                        {
                                            <Matcher<*mut Node>>::ctor_Node_ptr(t_12.p(), control);
                                            t_12.live()
                                        },
                                    );
                                    t_10.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_9.live(), c"branch".as_ptr(), &raw const branch);
                            }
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
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                        158,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_15.live(), a_14);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            {
                                rt::temp!(t_18, Matcher<*mut Node>);
                                rt::temp!(t_17, Matcher<*mut Node>);
                                rt::temp!(t_16, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_16.p(), {
                                    IsIfTrue(t_17.p(), {
                                        <Matcher<*mut Node>>::ctor_Node_ptr(t_18.p(), branch);
                                        t_18.live()
                                    });
                                    t_17.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_16.live(), c"if_false".as_ptr(), &raw const if_false);
                            }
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
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                        159,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_21.live(), a_20);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            {
                                rt::temp!(t_24, Matcher<*mut Node>);
                                rt::temp!(t_23, Matcher<*mut Node>);
                                rt::temp!(t_22, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_22.p(), {
                                    IsIfFalse(t_23.p(), {
                                        <Matcher<*mut Node>>::ctor_Node_ptr(t_24.p(), branch);
                                        t_24.live()
                                    });
                                    t_23.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_22.live(), c"if_true".as_ptr(), &raw const if_true);
                            }
                            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_25, Message);
                                    rt::temp!(t_27, AssertHelper);
                                    Message::ctor(t_25.p());
                                    let a_26 = t_25.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_27.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                        160,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_27.live(), a_26);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_BranchHint_BranchHint(
                                &raw mut gtest_ar,
                                c"NegateBranchHint(hint)".as_ptr(),
                                c"BranchHintOf(branch->op())".as_ptr(),
                                &NegateBranchHint(hint),
                                &BranchHintOf(Node::op(branch)),
                            );
                            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_28, Message);
                                    rt::temp!(t_30, AssertHelper);
                                    Message::ctor(t_28.p());
                                    let a_29 = t_28.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_30.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                        161,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_30.live(), a_29);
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

pub static CommonOperatorReducerTest_BranchWithBooleanNot_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CommonOperatorReducerTest_BranchWithBooleanNot_Test_test_info_() {
    *CommonOperatorReducerTest_BranchWithBooleanNot_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_966a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchWithBooleanNot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorReducerTest(),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                146,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                146,
            ),
            unique_ptr_966a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorReducerTest_BranchWithBooleanNot_Test>>(
                    TestFactoryImpl::<CommonOperatorReducerTest_BranchWithBooleanNot_Test>::internal_new_4715b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTest_BranchWithBooleanNot_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorReducerTest::dtor(this as *mut CommonOperatorReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_BranchWithSelect_Test {
    pub base: CommonOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_BranchWithSelect_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest_BranchWithSelect_Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest_BranchWithSelect_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest_BranchWithSelect_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest_BranchWithSelect_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest_BranchWithSelect_Test),
    pub Setup:
        unsafe fn(*mut CommonOperatorReducerTest_BranchWithSelect_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_BranchWithSelect_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTest_BranchWithSelect_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTest_BranchWithSelect_Test_vtable {
        destroy: CommonOperatorReducerTest_BranchWithSelect_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorReducerTest_BranchWithSelect_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorReducerTest_BranchWithSelect_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorReducerTest_BranchWithSelect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorReducerTest::ctor(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorReducerTest_BranchWithSelect_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
        for hint in rt::values_in(kBranchHints.p()) {
            let mut hint_done = false;
            while !hint_done {
                {
                    rt::local!(gtest_trace_167, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_167,
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            167,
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
                    let _gtest_trace_167 = rt::guard(gtest_trace_167);
                    while !hint_done {
                        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                        let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                            GraphTest::graph(this as *mut GraphTest),
                            CommonOperatorBuilder::Branch(
                                GraphTest::common(this as *mut GraphTest),
                                hint,
                                branch_semantics::kUnspecified,
                            ),
                            TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                GraphTest::graph(this as *mut GraphTest),
                                CommonOperatorBuilder::Select(
                                    GraphTest::common(this as *mut GraphTest),
                                    machine_representation::kTagged,
                                    branch_hint::kNone,
                                    branch_semantics::kUnspecified,
                                ),
                                value,
                                GraphTest::FalseConstant(this as *mut GraphTest),
                                GraphTest::TrueConstant(this as *mut GraphTest),
                            ),
                            control,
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
                        let r = CommonOperatorReducerTest::Reduce(
                            this as *mut CommonOperatorReducerTest,
                            branch,
                            branch_semantics::kJS,
                            MachineOperatorBuilder::kNoFlags,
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
                                                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                            __size_: 65,
                                            _of: std::marker::PhantomData,
                                        },
                                        177,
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
                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                &raw mut gtest_ar,
                                c"branch".as_ptr(),
                                c"r.replacement()".as_ptr(),
                                &raw const branch,
                                &r.replacement(),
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
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                        178,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_8.live(), a_7);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            {
                                rt::temp!(t_11, Matcher<*mut Node>);
                                rt::temp!(t_12, Matcher<*mut Node>);
                                rt::temp!(t_10, Matcher<*mut Node>);
                                rt::temp!(t_9, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_9.p(), {
                                    IsBranch(
                                        t_10.p(),
                                        {
                                            <Matcher<*mut Node>>::ctor_Node_ptr(t_11.p(), value);
                                            t_11.live()
                                        },
                                        {
                                            <Matcher<*mut Node>>::ctor_Node_ptr(t_12.p(), control);
                                            t_12.live()
                                        },
                                    );
                                    t_10.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_9.live(), c"branch".as_ptr(), &raw const branch);
                            }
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
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                        179,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_15.live(), a_14);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            {
                                rt::temp!(t_18, Matcher<*mut Node>);
                                rt::temp!(t_17, Matcher<*mut Node>);
                                rt::temp!(t_16, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_16.p(), {
                                    IsIfTrue(t_17.p(), {
                                        <Matcher<*mut Node>>::ctor_Node_ptr(t_18.p(), branch);
                                        t_18.live()
                                    });
                                    t_17.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_16.live(), c"if_false".as_ptr(), &raw const if_false);
                            }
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
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                        180,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_21.live(), a_20);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            {
                                rt::temp!(t_24, Matcher<*mut Node>);
                                rt::temp!(t_23, Matcher<*mut Node>);
                                rt::temp!(t_22, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_22.p(), {
                                    IsIfFalse(t_23.p(), {
                                        <Matcher<*mut Node>>::ctor_Node_ptr(t_24.p(), branch);
                                        t_24.live()
                                    });
                                    t_23.live()
                                });
                                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_22.live(), c"if_true".as_ptr(), &raw const if_true);
                            }
                            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_25, Message);
                                    rt::temp!(t_27, AssertHelper);
                                    Message::ctor(t_25.p());
                                    let a_26 = t_25.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_27.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                        181,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_27.live(), a_26);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_BranchHint_BranchHint(
                                &raw mut gtest_ar,
                                c"NegateBranchHint(hint)".as_ptr(),
                                c"BranchHintOf(branch->op())".as_ptr(),
                                &NegateBranchHint(hint),
                                &BranchHintOf(Node::op(branch)),
                            );
                            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_28, Message);
                                    rt::temp!(t_30, AssertHelper);
                                    Message::ctor(t_28.p());
                                    let a_29 = t_28.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_30.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                        182,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_30.live(), a_29);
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

pub static CommonOperatorReducerTest_BranchWithSelect_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CommonOperatorReducerTest_BranchWithSelect_Test_test_info_() {
    *CommonOperatorReducerTest_BranchWithSelect_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4fcf_64fcf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchWithSelect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorReducerTest(),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                165,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                165,
            ),
            __Cr_unique_ptr_4fcf_64fcf::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorReducerTest_BranchWithSelect_Test>>(
                    TestFactoryImpl::<CommonOperatorReducerTest_BranchWithSelect_Test>::internal_new_134ca(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTest_BranchWithSelect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorReducerTest::dtor(this as *mut CommonOperatorReducerTest); }
}

// -----------------------------------------------------------------------------
// Merge

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_MergeOfUnusedDiamond0_Test {
    pub base: CommonOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_MergeOfUnusedDiamond0_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest_MergeOfUnusedDiamond0_Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest_MergeOfUnusedDiamond0_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest_MergeOfUnusedDiamond0_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest_MergeOfUnusedDiamond0_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest_MergeOfUnusedDiamond0_Test),
    pub Setup:
        unsafe fn(*mut CommonOperatorReducerTest_MergeOfUnusedDiamond0_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_MergeOfUnusedDiamond0_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTest_MergeOfUnusedDiamond0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTest_MergeOfUnusedDiamond0_Test_vtable {
        destroy: CommonOperatorReducerTest_MergeOfUnusedDiamond0_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorReducerTest_MergeOfUnusedDiamond0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorReducerTest_MergeOfUnusedDiamond0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorReducerTest_MergeOfUnusedDiamond0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorReducerTest::ctor(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorReducerTest_MergeOfUnusedDiamond0_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Merge
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Branch(
                GraphTest::common(this as *mut GraphTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            value,
            control,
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
        let r = CommonOperatorReducerTest::Reduce(
            this as *mut CommonOperatorReducerTest,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
                if_true,
                if_false,
            ),
            branch_semantics::kJS,
            MachineOperatorBuilder::kNoFlags,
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
                            __data_: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        199,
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
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"control".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const control,
                &r.replacement(),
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        200,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_9, Matcher<*mut Node>);
                rt::temp!(t_8, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_8.p(), {
                    IsDead(t_9.p());
                    t_9.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_8.live(), c"branch".as_ptr(), &raw const branch);
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        201,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static CommonOperatorReducerTest_MergeOfUnusedDiamond0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CommonOperatorReducerTest_MergeOfUnusedDiamond0_Test_test_info_() {
    *CommonOperatorReducerTest_MergeOfUnusedDiamond0_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_500a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergeOfUnusedDiamond0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorReducerTest(),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                190,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                190,
            ),
            unique_ptr_500a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorReducerTest_MergeOfUnusedDiamond0_Test>>(
                    TestFactoryImpl::<CommonOperatorReducerTest_MergeOfUnusedDiamond0_Test>::internal_new_26b77(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTest_MergeOfUnusedDiamond0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorReducerTest::dtor(this as *mut CommonOperatorReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_MergeOfUnusedDiamond1_Test {
    pub base: CommonOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_MergeOfUnusedDiamond1_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest_MergeOfUnusedDiamond1_Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest_MergeOfUnusedDiamond1_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest_MergeOfUnusedDiamond1_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest_MergeOfUnusedDiamond1_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest_MergeOfUnusedDiamond1_Test),
    pub Setup:
        unsafe fn(*mut CommonOperatorReducerTest_MergeOfUnusedDiamond1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_MergeOfUnusedDiamond1_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTest_MergeOfUnusedDiamond1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTest_MergeOfUnusedDiamond1_Test_vtable {
        destroy: CommonOperatorReducerTest_MergeOfUnusedDiamond1_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorReducerTest_MergeOfUnusedDiamond1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorReducerTest_MergeOfUnusedDiamond1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorReducerTest_MergeOfUnusedDiamond1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorReducerTest::ctor(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorReducerTest_MergeOfUnusedDiamond1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let value = GraphTest::Parameter(this as *mut GraphTest, 0);
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Branch(
                GraphTest::common(this as *mut GraphTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            value,
            control,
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
        let r = CommonOperatorReducerTest::Reduce(
            this as *mut CommonOperatorReducerTest,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
                if_false,
                if_true,
            ),
            branch_semantics::kJS,
            MachineOperatorBuilder::kNoFlags,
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
                            __data_: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        214,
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
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"control".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const control,
                &r.replacement(),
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        215,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_9, Matcher<*mut Node>);
                rt::temp!(t_8, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_8.p(), {
                    IsDead(t_9.p());
                    t_9.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_8.live(), c"branch".as_ptr(), &raw const branch);
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        216,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static CommonOperatorReducerTest_MergeOfUnusedDiamond1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CommonOperatorReducerTest_MergeOfUnusedDiamond1_Test_test_info_() {
    *CommonOperatorReducerTest_MergeOfUnusedDiamond1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7c6f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergeOfUnusedDiamond1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorReducerTest(),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                205,
            ),
            unique_ptr_7c6f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorReducerTest_MergeOfUnusedDiamond1_Test>>(
                    TestFactoryImpl::<CommonOperatorReducerTest_MergeOfUnusedDiamond1_Test>::internal_new_56bc3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTest_MergeOfUnusedDiamond1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorReducerTest::dtor(this as *mut CommonOperatorReducerTest); }
}

// -----------------------------------------------------------------------------
// EffectPhi

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_EffectPhiWithMerge_Test {
    pub base: CommonOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_EffectPhiWithMerge_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest_EffectPhiWithMerge_Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest_EffectPhiWithMerge_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest_EffectPhiWithMerge_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest_EffectPhiWithMerge_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest_EffectPhiWithMerge_Test),
    pub Setup:
        unsafe fn(*mut CommonOperatorReducerTest_EffectPhiWithMerge_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_EffectPhiWithMerge_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTest_EffectPhiWithMerge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTest_EffectPhiWithMerge_Test_vtable {
        destroy: CommonOperatorReducerTest_EffectPhiWithMerge_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorReducerTest_EffectPhiWithMerge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorReducerTest_EffectPhiWithMerge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorReducerTest_EffectPhiWithMerge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorReducerTest::ctor(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorReducerTest_EffectPhiWithMerge_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // EffectPhi
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kMaxInputs: i32 = 64;
        rt::local!(inputs, [*mut Node; 64]);
        let input = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), kOp0.p());
        let mut input_count_i: i32 = 2;
        while input_count_i <= kMaxInputs.wrapping_sub(1) {
            let mut input_count_done = false;
            while !input_count_done {
                let input_count = input_count_i;
                while !input_count_done {
                    {
                        rt::local!(gtest_trace_228, ScopedTrace);
                        {
                            rt::temp!(t_1, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_228,
                                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                228,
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
                        let _gtest_trace_228 = rt::guard(gtest_trace_228);
                        while !input_count_done {
                            {
                                let value_input_count = input_count.wrapping_sub(1);
                                for i in 0..value_input_count {
                                    *(inputs as *mut *mut Node).offset(i as isize) =
                                        TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                }
                                let merge = TFGraph::NewNode_i32(
                                    GraphTest::graph(this as *mut GraphTest),
                                    CommonOperatorBuilder::Merge(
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
                                rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
                                StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
                                let _editor = rt::guard(editor);
                                {
                                    rt::temp!(t_3, Matcher<*mut Node>);
                                    rt::temp!(t_2, internal_MockSpec_fn_af0de);
                                    MockAdvancedReducerEditor::gmock_Revisit(
                                        t_2.p(),
                                        editor as *mut MockAdvancedReducerEditor,
                                        {
                                            <Matcher<*mut Node>>::ctor_Node_ptr(t_3.p(), merge);
                                            t_3.live()
                                        },
                                    );
                                    internal_MockSpec_fn_af0de::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_97a2a(internal_MockSpec_fn_af0de::call(t_2.live(), WithoutMatchers::Get(), std::ptr::null_mut::<rt::c_void>()), c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(), 240, c"editor".as_ptr(), c"Revisit(merge)".as_ptr());
                                }
                                let r = CommonOperatorReducerTest::Reduce_Editor_ptr(
                                    this as *mut CommonOperatorReducerTest,
                                    editor as *mut AdvancedReducer_Editor,
                                    TFGraph::NewNode_i32(
                                        GraphTest::graph(this as *mut GraphTest),
                                        CommonOperatorBuilder::EffectPhi(
                                            GraphTest::common(this as *mut GraphTest),
                                            value_input_count,
                                        ),
                                        input_count,
                                        inputs as *const *mut Node,
                                        false,
                                    ),
                                    branch_semantics::kJS,
                                    MachineOperatorBuilder::kNoFlags,
                                );
                                {
                                    let mut gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                        expected_result: true,
                                    };
                                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                        {
                                            rt::temp!(t_5, Message);
                                            rt::temp!(t_8, basic_string<i8>);
                                            rt::temp!(t_7, AssertHelper);
                                            Message::ctor(t_5.p());
                                            let a_6 = t_5.live() as *const Message;
                                            AssertHelper::ctor_string_view(t_7.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(), __size_: 65, _of: std::marker::PhantomData }, 246, <basic_string<i8>>::to_string_view({
                                                GetBoolAssertionFailureMessage(t_8.p(), &raw const gtest_are_.assertion_result, c"r.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                t_8.live()
                                            }));
                                            AssertHelper::op_assign(t_7.live(), a_6);
                                        }
                                        return;
                                    }
                                }
                                {
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                        &raw mut gtest_ar,
                                        c"input".as_ptr(),
                                        c"r.replacement()".as_ptr(),
                                        &raw const input,
                                        &r.replacement(),
                                    );
                                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                        {
                                            rt::temp!(t_9, Message);
                                            rt::temp!(t_11, AssertHelper);
                                            Message::ctor(t_9.p());
                                            let a_10 = t_9.live() as *const Message;
                                            AssertHelper::ctor(
                                                t_11.p(),
                                                TestPartResult::kNonFatalFailure,
                                                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                                247,
                                                AssertionResult::failure_message(&raw const gtest_ar),
                                            );
                                            AssertHelper::op_assign(t_11.live(), a_10);
                                        }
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

pub static CommonOperatorReducerTest_EffectPhiWithMerge_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CommonOperatorReducerTest_EffectPhiWithMerge_Test_test_info_() {
    *CommonOperatorReducerTest_EffectPhiWithMerge_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ab38);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EffectPhiWithMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorReducerTest(),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                224,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                224,
            ),
            unique_ptr_ab38::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorReducerTest_EffectPhiWithMerge_Test>>(
                    TestFactoryImpl::<CommonOperatorReducerTest_EffectPhiWithMerge_Test>::internal_new_8f674(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTest_EffectPhiWithMerge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorReducerTest::dtor(this as *mut CommonOperatorReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_EffectPhiWithLoop_Test {
    pub base: CommonOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_EffectPhiWithLoop_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest_EffectPhiWithLoop_Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest_EffectPhiWithLoop_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest_EffectPhiWithLoop_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest_EffectPhiWithLoop_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest_EffectPhiWithLoop_Test),
    pub Setup:
        unsafe fn(*mut CommonOperatorReducerTest_EffectPhiWithLoop_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_EffectPhiWithLoop_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTest_EffectPhiWithLoop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTest_EffectPhiWithLoop_Test_vtable {
        destroy: CommonOperatorReducerTest_EffectPhiWithLoop_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorReducerTest_EffectPhiWithLoop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorReducerTest_EffectPhiWithLoop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorReducerTest_EffectPhiWithLoop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorReducerTest::ctor(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorReducerTest_EffectPhiWithLoop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let e0 = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), kOp0.p());
        let loop_ = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Loop(GraphTest::common(this as *mut GraphTest), 2, &FeedbackSource::new()),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        Node::ReplaceInput(loop_, 1, loop_);
        let ephi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::EffectPhi(GraphTest::common(this as *mut GraphTest), 2),
            e0,
            e0,
            loop_,
        );
        Node::ReplaceInput(ephi, 1, ephi);
        rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
        StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
        let _editor = rt::guard(editor);
        {
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_1, internal_MockSpec_fn_af0de);
            MockAdvancedReducerEditor::gmock_Revisit(t_1.p(), editor as *mut MockAdvancedReducerEditor, {
                <Matcher<*mut Node>>::ctor_Node_ptr(t_2.p(), loop_);
                t_2.live()
            });
            internal_MockSpec_fn_af0de::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_97a2a(
                internal_MockSpec_fn_af0de::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                260,
                c"editor".as_ptr(),
                c"Revisit(loop)".as_ptr(),
            );
        }
        let r = CommonOperatorReducerTest::Reduce_Editor_ptr(
            this as *mut CommonOperatorReducerTest,
            editor as *mut AdvancedReducer_Editor,
            ephi,
            branch_semantics::kJS,
            MachineOperatorBuilder::kNoFlags,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        262,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"e0".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const e0,
                &r.replacement(),
            );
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        263,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static CommonOperatorReducerTest_EffectPhiWithLoop_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CommonOperatorReducerTest_EffectPhiWithLoop_Test_test_info_() {
    *CommonOperatorReducerTest_EffectPhiWithLoop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c0ad);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EffectPhiWithLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorReducerTest(),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                252,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                252,
            ),
            unique_ptr_c0ad::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorReducerTest_EffectPhiWithLoop_Test>>(
                    TestFactoryImpl::<CommonOperatorReducerTest_EffectPhiWithLoop_Test>::internal_new_5fc3c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTest_EffectPhiWithLoop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorReducerTest::dtor(this as *mut CommonOperatorReducerTest); }
}

// -----------------------------------------------------------------------------
// Phi

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_PhiWithMerge_Test {
    pub base: CommonOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_PhiWithMerge_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest_PhiWithMerge_Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest_PhiWithMerge_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest_PhiWithMerge_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest_PhiWithMerge_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest_PhiWithMerge_Test),
    pub Setup: unsafe fn(*mut CommonOperatorReducerTest_PhiWithMerge_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_PhiWithMerge_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTest_PhiWithMerge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTest_PhiWithMerge_Test_vtable {
        destroy: CommonOperatorReducerTest_PhiWithMerge_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorReducerTest_PhiWithMerge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorReducerTest_PhiWithMerge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorReducerTest_PhiWithMerge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorReducerTest::ctor(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorReducerTest_PhiWithMerge_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Phi
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kMaxInputs: i32 = 64;
        rt::local!(inputs, [*mut Node; 64]);
        let input = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), kOp0.p());
        let mut input_count_i: i32 = 2;
        while input_count_i <= kMaxInputs.wrapping_sub(1) {
            let mut input_count_done = false;
            while !input_count_done {
                let input_count = input_count_i;
                while !input_count_done {
                    {
                        rt::local!(gtest_trace_275, ScopedTrace);
                        {
                            rt::temp!(t_1, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_275,
                                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                                275,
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
                        let _gtest_trace_275 = rt::guard(gtest_trace_275);
                        while !input_count_done {
                            let value_input_count = input_count.wrapping_sub(1);
                            for rep in rt::values_in(kMachineRepresentations.p()) {
                                let mut rep_done = false;
                                while !rep_done {
                                    {
                                        rt::local!(gtest_trace_277, ScopedTrace);
                                        {
                                            rt::temp!(t_2, Message);
                                            ScopedTrace::ctor_Message(
                                                gtest_trace_277,
                                                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc"
                                                    .as_ptr(),
                                                277,
                                                Message::op_shl_MachineRepresentation(
                                                    Message::op_shl_i8_array_ref::<4>(
                                                        Message::op_shl_i8_array_ref::<4>(
                                                            {
                                                                Message::ctor(t_2.p());
                                                                t_2.live()
                                                            },
                                                            c"rep".as_ptr() as *const [i8; 4],
                                                        ),
                                                        c" = ".as_ptr() as *const [i8; 4],
                                                    ),
                                                    rep,
                                                ),
                                            );
                                        }
                                        let _gtest_trace_277 = rt::guard(gtest_trace_277);
                                        while !rep_done {
                                            {
                                                for i in 0..value_input_count {
                                                    *(inputs as *mut *mut Node).offset(i as isize) =
                                                        TFGraph::start(GraphTest::graph(this as *mut GraphTest));
                                                }
                                                let merge = TFGraph::NewNode_i32(
                                                    GraphTest::graph(this as *mut GraphTest),
                                                    CommonOperatorBuilder::Merge(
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
                                                rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
                                                StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
                                                let _editor = rt::guard(editor);
                                                {
                                                    rt::temp!(t_4, Matcher<*mut Node>);
                                                    rt::temp!(t_3, internal_MockSpec_fn_af0de);
                                                    MockAdvancedReducerEditor::gmock_Revisit(
                                                        t_3.p(),
                                                        editor as *mut MockAdvancedReducerEditor,
                                                        {
                                                            <Matcher<*mut Node>>::ctor_Node_ptr(t_4.p(), merge);
                                                            t_4.live()
                                                        },
                                                    );
                                                    internal_MockSpec_fn_af0de::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_97a2a(internal_MockSpec_fn_af0de::call(t_3.live(), WithoutMatchers::Get(), std::ptr::null_mut::<rt::c_void>()), c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(), 288, c"editor".as_ptr(), c"Revisit(merge)".as_ptr());
                                                }
                                                let r = CommonOperatorReducerTest::Reduce_Editor_ptr(
                                                    this as *mut CommonOperatorReducerTest,
                                                    editor as *mut AdvancedReducer_Editor,
                                                    TFGraph::NewNode_i32(
                                                        GraphTest::graph(this as *mut GraphTest),
                                                        CommonOperatorBuilder::Phi(
                                                            GraphTest::common(this as *mut GraphTest),
                                                            rep,
                                                            value_input_count,
                                                        ),
                                                        input_count,
                                                        inputs as *const *mut Node,
                                                        false,
                                                    ),
                                                    branch_semantics::kJS,
                                                    MachineOperatorBuilder::kNoFlags,
                                                );
                                                {
                                                    let mut gtest_are_ = AssertionResultExpectation {
                                                        assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                                        expected_result: true,
                                                    };
                                                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                        {
                                                            rt::temp!(t_6, Message);
                                                            rt::temp!(t_9, basic_string<i8>);
                                                            rt::temp!(t_8, AssertHelper);
                                                            Message::ctor(t_6.p());
                                                            let a_7 = t_6.live() as *const Message;
                                                            AssertHelper::ctor_string_view(t_8.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(), __size_: 65, _of: std::marker::PhantomData }, 294, <basic_string<i8>>::to_string_view({
                                                                GetBoolAssertionFailureMessage(t_9.p(), &raw const gtest_are_.assertion_result, c"r.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                                t_9.live()
                                                            }));
                                                            AssertHelper::op_assign(t_8.live(), a_7);
                                                        }
                                                        return;
                                                    }
                                                }
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                        &raw mut gtest_ar,
                                                        c"input".as_ptr(),
                                                        c"r.replacement()".as_ptr(),
                                                        &raw const input,
                                                        &r.replacement(),
                                                    );
                                                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                        {
                                                            rt::temp!(t_10, Message);
                                                            rt::temp!(t_12, AssertHelper);
                                                            Message::ctor(t_10.p());
                                                            let a_11 = t_10.live() as *const Message;
                                                            AssertHelper::ctor(t_12.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(), 295, AssertionResult::failure_message(&raw const gtest_ar));
                                                            AssertHelper::op_assign(t_12.live(), a_11);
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
            input_count_i = input_count_i.wrapping_add(1);
        }
    }
}

pub static CommonOperatorReducerTest_PhiWithMerge_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CommonOperatorReducerTest_PhiWithMerge_Test_test_info_() {
    *CommonOperatorReducerTest_PhiWithMerge_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c709);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PhiWithMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorReducerTest(),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                271,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                271,
            ),
            unique_ptr_c709::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorReducerTest_PhiWithMerge_Test>>(
                    TestFactoryImpl::<CommonOperatorReducerTest_PhiWithMerge_Test>::internal_new_11725(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTest_PhiWithMerge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorReducerTest::dtor(this as *mut CommonOperatorReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_PhiWithLoop_Test {
    pub base: CommonOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_PhiWithLoop_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest_PhiWithLoop_Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest_PhiWithLoop_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest_PhiWithLoop_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest_PhiWithLoop_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest_PhiWithLoop_Test),
    pub Setup: unsafe fn(*mut CommonOperatorReducerTest_PhiWithLoop_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_PhiWithLoop_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTest_PhiWithLoop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTest_PhiWithLoop_Test_vtable {
        destroy: CommonOperatorReducerTest_PhiWithLoop_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorReducerTest_PhiWithLoop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorReducerTest_PhiWithLoop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorReducerTest_PhiWithLoop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorReducerTest::ctor(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorReducerTest_PhiWithLoop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let loop_ = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Loop(GraphTest::common(this as *mut GraphTest), 2, &FeedbackSource::new()),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        Node::ReplaceInput(loop_, 1, loop_);
        let phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Phi(GraphTest::common(this as *mut GraphTest), machine_representation::kTagged, 2),
            p0,
            p0,
            loop_,
        );
        Node::ReplaceInput(phi, 1, phi);
        rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
        StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
        let _editor = rt::guard(editor);
        {
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_1, internal_MockSpec_fn_af0de);
            MockAdvancedReducerEditor::gmock_Revisit(t_1.p(), editor as *mut MockAdvancedReducerEditor, {
                <Matcher<*mut Node>>::ctor_Node_ptr(t_2.p(), loop_);
                t_2.live()
            });
            internal_MockSpec_fn_af0de::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_97a2a(
                internal_MockSpec_fn_af0de::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                310,
                c"editor".as_ptr(),
                c"Revisit(loop)".as_ptr(),
            );
        }
        let r = CommonOperatorReducerTest::Reduce_Editor_ptr(
            this as *mut CommonOperatorReducerTest,
            editor as *mut AdvancedReducer_Editor,
            phi,
            branch_semantics::kMachine,
            MachineOperatorBuilder::kNoFlags,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        312,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"p0".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const p0,
                &r.replacement(),
            );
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        313,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static CommonOperatorReducerTest_PhiWithLoop_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CommonOperatorReducerTest_PhiWithLoop_Test_test_info_() {
    *CommonOperatorReducerTest_PhiWithLoop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_84c8_f84c8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PhiWithLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorReducerTest(),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                301,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                301,
            ),
            __Cr_unique_ptr_84c8_f84c8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorReducerTest_PhiWithLoop_Test>>(
                    TestFactoryImpl::<CommonOperatorReducerTest_PhiWithLoop_Test>::internal_new_f61aa(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTest_PhiWithLoop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorReducerTest::dtor(this as *mut CommonOperatorReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_PhiToFloat32Abs_Test {
    pub base: CommonOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_PhiToFloat32Abs_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest_PhiToFloat32Abs_Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest_PhiToFloat32Abs_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest_PhiToFloat32Abs_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest_PhiToFloat32Abs_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest_PhiToFloat32Abs_Test),
    pub Setup:
        unsafe fn(*mut CommonOperatorReducerTest_PhiToFloat32Abs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_PhiToFloat32Abs_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTest_PhiToFloat32Abs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTest_PhiToFloat32Abs_Test_vtable {
        destroy: CommonOperatorReducerTest_PhiToFloat32Abs_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorReducerTest_PhiToFloat32Abs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorReducerTest_PhiToFloat32Abs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorReducerTest_PhiToFloat32Abs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorReducerTest::ctor(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorReducerTest_PhiToFloat32Abs_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let c0 = GraphTest::Float32Constant(this as *mut GraphTest, 0.0f64 as f32);
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Float32LessThan(CommonOperatorReducerTest::machine(
                this as *mut CommonOperatorReducerTest,
            )),
            c0,
            p0,
        );
        let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Branch(
                GraphTest::common(this as *mut GraphTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            check,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let vtrue = p0;
        let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let vfalse = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Float32Sub(CommonOperatorReducerTest::machine(
                this as *mut CommonOperatorReducerTest,
            )),
            c0,
            p0,
        );
        let merge = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
            if_true,
            if_false,
        );
        let phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Phi(GraphTest::common(this as *mut GraphTest), machine_representation::kFloat32, 2),
            vtrue,
            vfalse,
            merge,
        );
        rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
        StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
        let _editor = rt::guard(editor);
        {
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_1, internal_MockSpec_fn_af0de);
            MockAdvancedReducerEditor::gmock_Revisit(t_1.p(), editor as *mut MockAdvancedReducerEditor, {
                <Matcher<*mut Node>>::ctor_Node_ptr(t_2.p(), merge);
                t_2.live()
            });
            internal_MockSpec_fn_af0de::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_97a2a(
                internal_MockSpec_fn_af0de::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                330,
                c"editor".as_ptr(),
                c"Revisit(merge)".as_ptr(),
            );
        }
        let r = CommonOperatorReducerTest::Reduce_Editor_ptr(
            this as *mut CommonOperatorReducerTest,
            editor as *mut AdvancedReducer_Editor,
            phi,
            branch_semantics::kMachine,
            MachineOperatorBuilder::kNoFlags,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        332,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, Matcher<*mut Node>);
                rt::temp!(t_9, Matcher<*mut Node>);
                rt::temp!(t_8, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_8.p(), {
                    IsFloat32Abs(t_9.p(), {
                        <Matcher<*mut Node>>::ctor_Node_ptr(t_10.p(), p0);
                        t_10.live()
                    });
                    t_9.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_8.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        333,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static CommonOperatorReducerTest_PhiToFloat32Abs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CommonOperatorReducerTest_PhiToFloat32Abs_Test_test_info_() {
    *CommonOperatorReducerTest_PhiToFloat32Abs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_86a8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PhiToFloat32Abs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorReducerTest(),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                317,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                317,
            ),
            unique_ptr_86a8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorReducerTest_PhiToFloat32Abs_Test>>(
                    TestFactoryImpl::<CommonOperatorReducerTest_PhiToFloat32Abs_Test>::internal_new_57b2c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTest_PhiToFloat32Abs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorReducerTest::dtor(this as *mut CommonOperatorReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_PhiToFloat64Abs_Test {
    pub base: CommonOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_PhiToFloat64Abs_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest_PhiToFloat64Abs_Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest_PhiToFloat64Abs_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest_PhiToFloat64Abs_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest_PhiToFloat64Abs_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest_PhiToFloat64Abs_Test),
    pub Setup:
        unsafe fn(*mut CommonOperatorReducerTest_PhiToFloat64Abs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_PhiToFloat64Abs_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTest_PhiToFloat64Abs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTest_PhiToFloat64Abs_Test_vtable {
        destroy: CommonOperatorReducerTest_PhiToFloat64Abs_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorReducerTest_PhiToFloat64Abs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorReducerTest_PhiToFloat64Abs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorReducerTest_PhiToFloat64Abs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorReducerTest::ctor(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorReducerTest_PhiToFloat64Abs_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let c0 = GraphTest::Float64Constant(this as *mut GraphTest, 0.0);
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Float64LessThan(CommonOperatorReducerTest::machine(
                this as *mut CommonOperatorReducerTest,
            )),
            c0,
            p0,
        );
        let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Branch(
                GraphTest::common(this as *mut GraphTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            check,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let vtrue = p0;
        let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let vfalse = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Float64Sub(CommonOperatorReducerTest::machine(
                this as *mut CommonOperatorReducerTest,
            )),
            c0,
            p0,
        );
        let merge = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
            if_true,
            if_false,
        );
        let phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Phi(GraphTest::common(this as *mut GraphTest), machine_representation::kFloat64, 2),
            vtrue,
            vfalse,
            merge,
        );
        rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
        StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
        let _editor = rt::guard(editor);
        {
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_1, internal_MockSpec_fn_af0de);
            MockAdvancedReducerEditor::gmock_Revisit(t_1.p(), editor as *mut MockAdvancedReducerEditor, {
                <Matcher<*mut Node>>::ctor_Node_ptr(t_2.p(), merge);
                t_2.live()
            });
            internal_MockSpec_fn_af0de::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_97a2a(
                internal_MockSpec_fn_af0de::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                350,
                c"editor".as_ptr(),
                c"Revisit(merge)".as_ptr(),
            );
        }
        let r = CommonOperatorReducerTest::Reduce_Editor_ptr(
            this as *mut CommonOperatorReducerTest,
            editor as *mut AdvancedReducer_Editor,
            phi,
            branch_semantics::kMachine,
            MachineOperatorBuilder::kNoFlags,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        352,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, Matcher<*mut Node>);
                rt::temp!(t_9, Matcher<*mut Node>);
                rt::temp!(t_8, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_8.p(), {
                    IsFloat64Abs(t_9.p(), {
                        <Matcher<*mut Node>>::ctor_Node_ptr(t_10.p(), p0);
                        t_10.live()
                    });
                    t_9.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_8.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        353,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static CommonOperatorReducerTest_PhiToFloat64Abs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CommonOperatorReducerTest_PhiToFloat64Abs_Test_test_info_() {
    *CommonOperatorReducerTest_PhiToFloat64Abs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0c57);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PhiToFloat64Abs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorReducerTest(),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                337,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                337,
            ),
            unique_ptr_0c57::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorReducerTest_PhiToFloat64Abs_Test>>(
                    TestFactoryImpl::<CommonOperatorReducerTest_PhiToFloat64Abs_Test>::internal_new_aa04a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTest_PhiToFloat64Abs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorReducerTest::dtor(this as *mut CommonOperatorReducerTest); }
}

// -----------------------------------------------------------------------------
// Return

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_ReturnWithPhiAndEffectPhiAndMerge_Test {
    pub base: CommonOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_ReturnWithPhiAndEffectPhiAndMerge_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest_ReturnWithPhiAndEffectPhiAndMerge_Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest_ReturnWithPhiAndEffectPhiAndMerge_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest_ReturnWithPhiAndEffectPhiAndMerge_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest_ReturnWithPhiAndEffectPhiAndMerge_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest_ReturnWithPhiAndEffectPhiAndMerge_Test),
    pub Setup: unsafe fn(
        *mut CommonOperatorReducerTest_ReturnWithPhiAndEffectPhiAndMerge_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_ReturnWithPhiAndEffectPhiAndMerge_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTest_ReturnWithPhiAndEffectPhiAndMerge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTest_ReturnWithPhiAndEffectPhiAndMerge_Test_vtable {
        destroy: CommonOperatorReducerTest_ReturnWithPhiAndEffectPhiAndMerge_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorReducerTest_ReturnWithPhiAndEffectPhiAndMerge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorReducerTest_ReturnWithPhiAndEffectPhiAndMerge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorReducerTest_ReturnWithPhiAndEffectPhiAndMerge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorReducerTest::ctor(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorReducerTest_ReturnWithPhiAndEffectPhiAndMerge_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Return
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let cond = GraphTest::Parameter(this as *mut GraphTest, 2);
        let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Branch(
                GraphTest::common(this as *mut GraphTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            cond,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let etrue = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let vtrue = GraphTest::Parameter(this as *mut GraphTest, 0);
        let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let efalse = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let vfalse = GraphTest::Parameter(this as *mut GraphTest, 1);
        let merge = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
            if_true,
            if_false,
        );
        let ephi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::EffectPhi(GraphTest::common(this as *mut GraphTest), 2),
            etrue,
            efalse,
            merge,
        );
        let phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Phi(GraphTest::common(this as *mut GraphTest), machine_representation::kTagged, 2),
            vtrue,
            vfalse,
            merge,
        );
        let zero = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Int32Constant(GraphTest::common(this as *mut GraphTest), 0),
        );
        let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Return(GraphTest::common(this as *mut GraphTest), 1),
            zero,
            phi,
            ephi,
            merge,
        );
        TFGraph::SetEnd(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::End(GraphTest::common(this as *mut GraphTest), 1),
                ret_,
            ),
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
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_2.p(), merge);
                    t_2.live()
                },
                {
                    IsDead(t_3.p());
                    t_3.live()
                },
            );
            MockSpec::<tuple_Matcher_Node_ptr_829d>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_a18a4(
                MockSpec::<tuple_Matcher_Node_ptr_829d>::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                379,
                c"editor".as_ptr(),
                c"Replace(merge, IsDead())".as_ptr(),
            );
        }
        {
            rt::temp!(t_6, Matcher<*mut Node>);
            rt::temp!(t_5, internal_MockSpec_fn_af0de);
            MockAdvancedReducerEditor::gmock_Revisit(t_5.p(), editor as *mut MockAdvancedReducerEditor, {
                <Matcher<*mut Node>>::ctor_Node_ptr(t_6.p(), TFGraph::end(GraphTest::graph(this as *mut GraphTest)));
                t_6.live()
            });
            internal_TypedExpectation_fn_466db::Times(
                internal_MockSpec_fn_af0de::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_97a2a(
                    internal_MockSpec_fn_af0de::call(
                        t_5.live(),
                        WithoutMatchers::Get(),
                        std::ptr::null_mut::<rt::c_void>(),
                    ),
                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                    380,
                    c"editor".as_ptr(),
                    c"Revisit(graph()->end())".as_ptr(),
                ),
                2,
            );
        }
        let r = CommonOperatorReducerTest::Reduce_Editor_ptr(
            this as *mut CommonOperatorReducerTest,
            editor as *mut AdvancedReducer_Editor,
            ret_,
            branch_semantics::kJS,
            MachineOperatorBuilder::kNoFlags,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        382,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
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
            {
                rt::temp!(t_13, Matcher<*mut Node>);
                rt::temp!(t_12, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_12.p(), {
                    IsDead(t_13.p());
                    t_13.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_12.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        383,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_19, Matcher<*mut Node>);
                rt::temp!(t_21, Matcher<*mut Node>);
                rt::temp!(t_22, Matcher<*mut Node>);
                rt::temp!(t_23, Matcher<*mut Node>);
                rt::temp!(t_20, Matcher<*mut Node>);
                rt::temp!(t_25, Matcher<*mut Node>);
                rt::temp!(t_26, Matcher<*mut Node>);
                rt::temp!(t_27, Matcher<*mut Node>);
                rt::temp!(t_24, Matcher<*mut Node>);
                rt::temp!(t_18, Matcher<*mut Node>);
                rt::temp!(t_17, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_17.p(), {
                    IsEnd_Matcher_Node_ptr_ref_Matcher_Node_ptr_ref_Match(
                        t_18.p(),
                        {
                            <Matcher<*mut Node>>::ctor_Node_ptr(t_19.p(), ret_);
                            t_19.live()
                        },
                        {
                            IsReturn(
                                t_20.p(),
                                {
                                    <Matcher<*mut Node>>::ctor_Node_ptr(t_21.p(), vtrue);
                                    t_21.live()
                                },
                                {
                                    <Matcher<*mut Node>>::ctor_Node_ptr(t_22.p(), etrue);
                                    t_22.live()
                                },
                                {
                                    <Matcher<*mut Node>>::ctor_Node_ptr(t_23.p(), if_true);
                                    t_23.live()
                                },
                            );
                            t_20.live()
                        },
                        {
                            IsReturn(
                                t_24.p(),
                                {
                                    <Matcher<*mut Node>>::ctor_Node_ptr(t_25.p(), vfalse);
                                    t_25.live()
                                },
                                {
                                    <Matcher<*mut Node>>::ctor_Node_ptr(t_26.p(), efalse);
                                    t_26.live()
                                },
                                {
                                    <Matcher<*mut Node>>::ctor_Node_ptr(t_27.p(), if_false);
                                    t_27.live()
                                },
                            );
                            t_24.live()
                        },
                    );
                    t_18.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_17.live(), c"graph()->end()".as_ptr(), &TFGraph::end(GraphTest::graph(this as *mut GraphTest)));
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        385,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
    }
}

pub static CommonOperatorReducerTest_ReturnWithPhiAndEffectPhiAndMerge_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CommonOperatorReducerTest_ReturnWithPhiAndEffectPhiAndMerge_Test_test_info_() {
    *CommonOperatorReducerTest_ReturnWithPhiAndEffectPhiAndMerge_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_54a7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReturnWithPhiAndEffectPhiAndMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorReducerTest(),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                361,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                361,
            ),
            unique_ptr_54a7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CommonOperatorReducerTest_ReturnWithPhiAndEffectPhiAndMerge_Test>,
                >(TestFactoryImpl::<
                    CommonOperatorReducerTest_ReturnWithPhiAndEffectPhiAndMerge_Test,
                >::internal_new_476a6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTest_ReturnWithPhiAndEffectPhiAndMerge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorReducerTest::dtor(this as *mut CommonOperatorReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_MultiReturnWithPhiAndEffectPhiAndMerge_Test {
    pub base: CommonOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_MultiReturnWithPhiAndEffectPhiAndMerge_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest_MultiReturnWithPhiAndEffectPhiAndMerge_Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest_MultiReturnWithPhiAndEffectPhiAndMerge_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest_MultiReturnWithPhiAndEffectPhiAndMerge_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest_MultiReturnWithPhiAndEffectPhiAndMerge_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest_MultiReturnWithPhiAndEffectPhiAndMerge_Test),
    pub Setup: unsafe fn(
        *mut CommonOperatorReducerTest_MultiReturnWithPhiAndEffectPhiAndMerge_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_MultiReturnWithPhiAndEffectPhiAndMerge_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTest_MultiReturnWithPhiAndEffectPhiAndMerge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTest_MultiReturnWithPhiAndEffectPhiAndMerge_Test_vtable {
        destroy: CommonOperatorReducerTest_MultiReturnWithPhiAndEffectPhiAndMerge_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorReducerTest_MultiReturnWithPhiAndEffectPhiAndMerge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorReducerTest_MultiReturnWithPhiAndEffectPhiAndMerge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorReducerTest_MultiReturnWithPhiAndEffectPhiAndMerge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorReducerTest::ctor(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorReducerTest_MultiReturnWithPhiAndEffectPhiAndMerge_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let cond = GraphTest::Parameter(this as *mut GraphTest, 2);
        let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Branch(
                GraphTest::common(this as *mut GraphTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            cond,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let etrue = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let vtrue1 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let vtrue2 = GraphTest::Parameter(this as *mut GraphTest, 1);
        let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
            branch,
        );
        let efalse = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let vfalse1 = GraphTest::Parameter(this as *mut GraphTest, 1);
        let vfalse2 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let merge = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
            if_true,
            if_false,
        );
        let ephi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::EffectPhi(GraphTest::common(this as *mut GraphTest), 2),
            etrue,
            efalse,
            merge,
        );
        let phi1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Phi(GraphTest::common(this as *mut GraphTest), machine_representation::kTagged, 2),
            vtrue1,
            vfalse1,
            merge,
        );
        let phi2 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Phi(GraphTest::common(this as *mut GraphTest), machine_representation::kTagged, 2),
            vtrue2,
            vfalse2,
            merge,
        );
        let zero = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Int32Constant(GraphTest::common(this as *mut GraphTest), 0),
        );
        let ret_ = TFGraph::NewNode_Node_ptr_6ece(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Return(GraphTest::common(this as *mut GraphTest), 2),
            zero,
            phi1,
            phi2,
            ephi,
            merge,
        );
        TFGraph::SetEnd(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::End(GraphTest::common(this as *mut GraphTest), 1),
                ret_,
            ),
        );
        rt::local!(editor, StrictMock<MockAdvancedReducerEditor>);
        StrictMock::<MockAdvancedReducerEditor>::testing_ctor_b6eec(editor);
        let _editor = rt::guard(editor);
        let r = CommonOperatorReducerTest::Reduce_Editor_ptr(
            this as *mut CommonOperatorReducerTest,
            editor as *mut AdvancedReducer_Editor,
            ret_,
            branch_semantics::kJS,
            MachineOperatorBuilder::kNoFlags,
        );
        // For now a return with multiple return values should not be reduced.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!r.Changed()),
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
                            __data_: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        413,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!r.Changed()".as_ptr(),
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
    }
}

pub static CommonOperatorReducerTest_MultiReturnWithPhiAndEffectPhiAndMerge_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CommonOperatorReducerTest_MultiReturnWithPhiAndEffectPhiAndMerge_Test_test_info_() {
    *CommonOperatorReducerTest_MultiReturnWithPhiAndEffectPhiAndMerge_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_23ae_923ae);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MultiReturnWithPhiAndEffectPhiAndMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorReducerTest(),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                388,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                388,
            ),
            __Cr_unique_ptr_23ae_923ae::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CommonOperatorReducerTest_MultiReturnWithPhiAndEffectPhiAndMerge_Test>,
                >(TestFactoryImpl::<
                    CommonOperatorReducerTest_MultiReturnWithPhiAndEffectPhiAndMerge_Test,
                >::internal_new_d26e0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTest_MultiReturnWithPhiAndEffectPhiAndMerge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorReducerTest::dtor(this as *mut CommonOperatorReducerTest); }
}

// -----------------------------------------------------------------------------
// Select

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_SelectWithSameThenAndElse_Test {
    pub base: CommonOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_SelectWithSameThenAndElse_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest_SelectWithSameThenAndElse_Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest_SelectWithSameThenAndElse_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest_SelectWithSameThenAndElse_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest_SelectWithSameThenAndElse_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest_SelectWithSameThenAndElse_Test),
    pub Setup: unsafe fn(
        *mut CommonOperatorReducerTest_SelectWithSameThenAndElse_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_SelectWithSameThenAndElse_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTest_SelectWithSameThenAndElse_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTest_SelectWithSameThenAndElse_Test_vtable {
        destroy: CommonOperatorReducerTest_SelectWithSameThenAndElse_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorReducerTest_SelectWithSameThenAndElse_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorReducerTest_SelectWithSameThenAndElse_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorReducerTest_SelectWithSameThenAndElse_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorReducerTest::ctor(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorReducerTest_SelectWithSameThenAndElse_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Select
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let input = TFGraph::NewNode(GraphTest::graph(this as *mut GraphTest), kOp0.p());
        for hint in rt::values_in(kBranchHints.p()) {
            let mut hint_done = false;
            while !hint_done {
                {
                    rt::local!(gtest_trace_422, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_422,
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            422,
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
                    let _gtest_trace_422 = rt::guard(gtest_trace_422);
                    while !hint_done {
                        for rep in rt::values_in(kMachineRepresentations.p()) {
                            let mut rep_done = false;
                            while !rep_done {
                                {
                                    rt::local!(gtest_trace_423, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_423,
                                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc"
                                                .as_ptr(),
                                            423,
                                            Message::op_shl_MachineRepresentation(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<4>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"rep".as_ptr() as *const [i8; 4],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                rep,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_423 = rt::guard(gtest_trace_423);
                                    while !rep_done {
                                        let r = CommonOperatorReducerTest::Reduce(
                                            this as *mut CommonOperatorReducerTest,
                                            TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                                GraphTest::graph(this as *mut GraphTest),
                                                CommonOperatorBuilder::Select(
                                                    GraphTest::common(this as *mut GraphTest),
                                                    rep,
                                                    hint,
                                                    branch_semantics::kUnspecified,
                                                ),
                                                input,
                                                input,
                                                input,
                                            ),
                                            branch_semantics::kJS,
                                            MachineOperatorBuilder::kNoFlags,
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
                                                    AssertHelper::ctor_string_view(t_5.p(), TestPartResult::kFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(), __size_: 65, _of: std::marker::PhantomData }, 427, <basic_string<i8>>::to_string_view({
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
                                            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                                &raw mut gtest_ar,
                                                c"input".as_ptr(),
                                                c"r.replacement()".as_ptr(),
                                                &raw const input,
                                                &r.replacement(),
                                            );
                                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_7, Message);
                                                    rt::temp!(t_9, AssertHelper);
                                                    Message::ctor(t_7.p());
                                                    let a_8 = t_7.live() as *const Message;
                                                    AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(), 428, AssertionResult::failure_message(&raw const gtest_ar));
                                                    AssertHelper::op_assign(t_9.live(), a_8);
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

pub static CommonOperatorReducerTest_SelectWithSameThenAndElse_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CommonOperatorReducerTest_SelectWithSameThenAndElse_Test_test_info_() {
    *CommonOperatorReducerTest_SelectWithSameThenAndElse_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e776);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SelectWithSameThenAndElse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorReducerTest(),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                420,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                420,
            ),
            unique_ptr_e776::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorReducerTest_SelectWithSameThenAndElse_Test>>(
                    TestFactoryImpl::<CommonOperatorReducerTest_SelectWithSameThenAndElse_Test>::internal_new_0ac46(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTest_SelectWithSameThenAndElse_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorReducerTest::dtor(this as *mut CommonOperatorReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_SelectWithInt32ZeroConstant_Test {
    pub base: CommonOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_SelectWithInt32ZeroConstant_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest_SelectWithInt32ZeroConstant_Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest_SelectWithInt32ZeroConstant_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest_SelectWithInt32ZeroConstant_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest_SelectWithInt32ZeroConstant_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest_SelectWithInt32ZeroConstant_Test),
    pub Setup: unsafe fn(
        *mut CommonOperatorReducerTest_SelectWithInt32ZeroConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_SelectWithInt32ZeroConstant_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTest_SelectWithInt32ZeroConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTest_SelectWithInt32ZeroConstant_Test_vtable {
        destroy: CommonOperatorReducerTest_SelectWithInt32ZeroConstant_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorReducerTest_SelectWithInt32ZeroConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorReducerTest_SelectWithInt32ZeroConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorReducerTest_SelectWithInt32ZeroConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorReducerTest::ctor(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorReducerTest_SelectWithInt32ZeroConstant_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let p1 = GraphTest::Parameter(this as *mut GraphTest, 1);
        let select = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Select(
                GraphTest::common(this as *mut GraphTest),
                machine_representation::kTagged,
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            GraphTest::Int32Constant(this as *mut GraphTest, 0),
            p0,
            p1,
        );
        let r = CommonOperatorReducerTest::Reduce(
            this as *mut CommonOperatorReducerTest,
            select,
            branch_semantics::kMachine,
            MachineOperatorBuilder::kNoFlags,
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
                            __data_: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        441,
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
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"p1".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const p1,
                &r.replacement(),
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        442,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static CommonOperatorReducerTest_SelectWithInt32ZeroConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CommonOperatorReducerTest_SelectWithInt32ZeroConstant_Test_test_info_() {
    *CommonOperatorReducerTest_SelectWithInt32ZeroConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9be4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SelectWithInt32ZeroConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorReducerTest(),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                434,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                434,
            ),
            unique_ptr_9be4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CommonOperatorReducerTest_SelectWithInt32ZeroConstant_Test>,
                >(TestFactoryImpl::<
                    CommonOperatorReducerTest_SelectWithInt32ZeroConstant_Test,
                >::internal_new_b2bdf());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTest_SelectWithInt32ZeroConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorReducerTest::dtor(this as *mut CommonOperatorReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_SelectWithInt32OneConstant_Test {
    pub base: CommonOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_SelectWithInt32OneConstant_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest_SelectWithInt32OneConstant_Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest_SelectWithInt32OneConstant_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest_SelectWithInt32OneConstant_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest_SelectWithInt32OneConstant_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest_SelectWithInt32OneConstant_Test),
    pub Setup: unsafe fn(
        *mut CommonOperatorReducerTest_SelectWithInt32OneConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_SelectWithInt32OneConstant_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTest_SelectWithInt32OneConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTest_SelectWithInt32OneConstant_Test_vtable {
        destroy: CommonOperatorReducerTest_SelectWithInt32OneConstant_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorReducerTest_SelectWithInt32OneConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorReducerTest_SelectWithInt32OneConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorReducerTest_SelectWithInt32OneConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorReducerTest::ctor(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorReducerTest_SelectWithInt32OneConstant_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let p1 = GraphTest::Parameter(this as *mut GraphTest, 1);
        let select = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Select(
                GraphTest::common(this as *mut GraphTest),
                machine_representation::kTagged,
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            GraphTest::Int32Constant(this as *mut GraphTest, 1),
            p0,
            p1,
        );
        let r = CommonOperatorReducerTest::Reduce(
            this as *mut CommonOperatorReducerTest,
            select,
            branch_semantics::kMachine,
            MachineOperatorBuilder::kNoFlags,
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
                            __data_: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        453,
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
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"p0".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const p0,
                &r.replacement(),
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        454,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static CommonOperatorReducerTest_SelectWithInt32OneConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CommonOperatorReducerTest_SelectWithInt32OneConstant_Test_test_info_() {
    *CommonOperatorReducerTest_SelectWithInt32OneConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3b11);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SelectWithInt32OneConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorReducerTest(),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                446,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                446,
            ),
            unique_ptr_3b11::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CommonOperatorReducerTest_SelectWithInt32OneConstant_Test>,
                >(TestFactoryImpl::<
                    CommonOperatorReducerTest_SelectWithInt32OneConstant_Test,
                >::internal_new_88619());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTest_SelectWithInt32OneConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorReducerTest::dtor(this as *mut CommonOperatorReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_SelectWithFalseConstant_Test {
    pub base: CommonOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_SelectWithFalseConstant_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest_SelectWithFalseConstant_Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest_SelectWithFalseConstant_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest_SelectWithFalseConstant_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest_SelectWithFalseConstant_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest_SelectWithFalseConstant_Test),
    pub Setup: unsafe fn(
        *mut CommonOperatorReducerTest_SelectWithFalseConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_SelectWithFalseConstant_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTest_SelectWithFalseConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTest_SelectWithFalseConstant_Test_vtable {
        destroy: CommonOperatorReducerTest_SelectWithFalseConstant_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorReducerTest_SelectWithFalseConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorReducerTest_SelectWithFalseConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorReducerTest_SelectWithFalseConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorReducerTest::ctor(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorReducerTest_SelectWithFalseConstant_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let p1 = GraphTest::Parameter(this as *mut GraphTest, 1);
        let select = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Select(
                GraphTest::common(this as *mut GraphTest),
                machine_representation::kTagged,
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            GraphTest::FalseConstant(this as *mut GraphTest),
            p0,
            p1,
        );
        let r = CommonOperatorReducerTest::Reduce(
            this as *mut CommonOperatorReducerTest,
            select,
            branch_semantics::kJS,
            MachineOperatorBuilder::kNoFlags,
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
                            __data_: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        465,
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
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"p1".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const p1,
                &r.replacement(),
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        466,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static CommonOperatorReducerTest_SelectWithFalseConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CommonOperatorReducerTest_SelectWithFalseConstant_Test_test_info_() {
    *CommonOperatorReducerTest_SelectWithFalseConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_98a7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SelectWithFalseConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorReducerTest(),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                458,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                458,
            ),
            unique_ptr_98a7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorReducerTest_SelectWithFalseConstant_Test>>(
                    TestFactoryImpl::<CommonOperatorReducerTest_SelectWithFalseConstant_Test>::internal_new_6b439(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTest_SelectWithFalseConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorReducerTest::dtor(this as *mut CommonOperatorReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_SelectWithTrueConstant_Test {
    pub base: CommonOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_SelectWithTrueConstant_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest_SelectWithTrueConstant_Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest_SelectWithTrueConstant_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest_SelectWithTrueConstant_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest_SelectWithTrueConstant_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest_SelectWithTrueConstant_Test),
    pub Setup: unsafe fn(
        *mut CommonOperatorReducerTest_SelectWithTrueConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_SelectWithTrueConstant_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTest_SelectWithTrueConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTest_SelectWithTrueConstant_Test_vtable {
        destroy: CommonOperatorReducerTest_SelectWithTrueConstant_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorReducerTest_SelectWithTrueConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorReducerTest_SelectWithTrueConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorReducerTest_SelectWithTrueConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorReducerTest::ctor(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorReducerTest_SelectWithTrueConstant_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let p1 = GraphTest::Parameter(this as *mut GraphTest, 1);
        let select = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Select(
                GraphTest::common(this as *mut GraphTest),
                machine_representation::kTagged,
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            GraphTest::TrueConstant(this as *mut GraphTest),
            p0,
            p1,
        );
        let r = CommonOperatorReducerTest::Reduce(
            this as *mut CommonOperatorReducerTest,
            select,
            branch_semantics::kJS,
            MachineOperatorBuilder::kNoFlags,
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
                            __data_: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        476,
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
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"p0".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const p0,
                &r.replacement(),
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        477,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static CommonOperatorReducerTest_SelectWithTrueConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CommonOperatorReducerTest_SelectWithTrueConstant_Test_test_info_() {
    *CommonOperatorReducerTest_SelectWithTrueConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_21cc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SelectWithTrueConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorReducerTest(),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                470,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                470,
            ),
            unique_ptr_21cc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorReducerTest_SelectWithTrueConstant_Test>>(
                    TestFactoryImpl::<CommonOperatorReducerTest_SelectWithTrueConstant_Test>::internal_new_47803(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTest_SelectWithTrueConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorReducerTest::dtor(this as *mut CommonOperatorReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_SelectToFloat32Abs_Test {
    pub base: CommonOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_SelectToFloat32Abs_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest_SelectToFloat32Abs_Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest_SelectToFloat32Abs_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest_SelectToFloat32Abs_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest_SelectToFloat32Abs_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest_SelectToFloat32Abs_Test),
    pub Setup:
        unsafe fn(*mut CommonOperatorReducerTest_SelectToFloat32Abs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_SelectToFloat32Abs_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTest_SelectToFloat32Abs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTest_SelectToFloat32Abs_Test_vtable {
        destroy: CommonOperatorReducerTest_SelectToFloat32Abs_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorReducerTest_SelectToFloat32Abs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorReducerTest_SelectToFloat32Abs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorReducerTest_SelectToFloat32Abs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorReducerTest::ctor(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorReducerTest_SelectToFloat32Abs_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let c0 = GraphTest::Float32Constant(this as *mut GraphTest, 0.0f64 as f32);
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Float32LessThan(CommonOperatorReducerTest::machine(
                this as *mut CommonOperatorReducerTest,
            )),
            c0,
            p0,
        );
        let select = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Select(
                GraphTest::common(this as *mut GraphTest),
                machine_representation::kFloat32,
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            check,
            p0,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                MachineOperatorBuilder::Float32Sub(CommonOperatorReducerTest::machine(
                    this as *mut CommonOperatorReducerTest,
                )),
                c0,
                p0,
            ),
        );
        let r = CommonOperatorReducerTest::Reduce(
            this as *mut CommonOperatorReducerTest,
            select,
            branch_semantics::kMachine,
            MachineOperatorBuilder::kNoFlags,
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
                            __data_: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        489,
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
                    IsFloat32Abs(t_6.p(), {
                        <Matcher<*mut Node>>::ctor_Node_ptr(t_7.p(), p0);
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        490,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static CommonOperatorReducerTest_SelectToFloat32Abs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CommonOperatorReducerTest_SelectToFloat32Abs_Test_test_info_() {
    *CommonOperatorReducerTest_SelectToFloat32Abs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2b6f_e2b6f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SelectToFloat32Abs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorReducerTest(),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                481,
            ),
            __Cr_unique_ptr_2b6f_e2b6f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorReducerTest_SelectToFloat32Abs_Test>>(
                    TestFactoryImpl::<CommonOperatorReducerTest_SelectToFloat32Abs_Test>::internal_new_57d39(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTest_SelectToFloat32Abs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorReducerTest::dtor(this as *mut CommonOperatorReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_SelectToFloat64Abs_Test {
    pub base: CommonOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_SelectToFloat64Abs_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest_SelectToFloat64Abs_Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest_SelectToFloat64Abs_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest_SelectToFloat64Abs_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest_SelectToFloat64Abs_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest_SelectToFloat64Abs_Test),
    pub Setup:
        unsafe fn(*mut CommonOperatorReducerTest_SelectToFloat64Abs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_SelectToFloat64Abs_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTest_SelectToFloat64Abs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTest_SelectToFloat64Abs_Test_vtable {
        destroy: CommonOperatorReducerTest_SelectToFloat64Abs_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorReducerTest_SelectToFloat64Abs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorReducerTest_SelectToFloat64Abs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorReducerTest_SelectToFloat64Abs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorReducerTest::ctor(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorReducerTest_SelectToFloat64Abs_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p0 = GraphTest::Parameter(this as *mut GraphTest, 0);
        let c0 = GraphTest::Float64Constant(this as *mut GraphTest, 0.0);
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Float64LessThan(CommonOperatorReducerTest::machine(
                this as *mut CommonOperatorReducerTest,
            )),
            c0,
            p0,
        );
        let select = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Select(
                GraphTest::common(this as *mut GraphTest),
                machine_representation::kFloat64,
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            check,
            p0,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                MachineOperatorBuilder::Float64Sub(CommonOperatorReducerTest::machine(
                    this as *mut CommonOperatorReducerTest,
                )),
                c0,
                p0,
            ),
        );
        let r = CommonOperatorReducerTest::Reduce(
            this as *mut CommonOperatorReducerTest,
            select,
            branch_semantics::kMachine,
            MachineOperatorBuilder::kNoFlags,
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
                            __data_: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        502,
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
                    IsFloat64Abs(t_6.p(), {
                        <Matcher<*mut Node>>::ctor_Node_ptr(t_7.p(), p0);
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
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        503,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static CommonOperatorReducerTest_SelectToFloat64Abs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CommonOperatorReducerTest_SelectToFloat64Abs_Test_test_info_() {
    *CommonOperatorReducerTest_SelectToFloat64Abs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6d28);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SelectToFloat64Abs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorReducerTest(),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                494,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                494,
            ),
            unique_ptr_6d28::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CommonOperatorReducerTest_SelectToFloat64Abs_Test>>(
                    TestFactoryImpl::<CommonOperatorReducerTest_SelectToFloat64Abs_Test>::internal_new_c8a86(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTest_SelectToFloat64Abs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorReducerTest::dtor(this as *mut CommonOperatorReducerTest); }
}

// -----------------------------------------------------------------------------
// Switch

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_SwitchInputMatchesCaseWithDefault_Test {
    pub base: CommonOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_SwitchInputMatchesCaseWithDefault_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest_SwitchInputMatchesCaseWithDefault_Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest_SwitchInputMatchesCaseWithDefault_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest_SwitchInputMatchesCaseWithDefault_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest_SwitchInputMatchesCaseWithDefault_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest_SwitchInputMatchesCaseWithDefault_Test),
    pub Setup: unsafe fn(
        *mut CommonOperatorReducerTest_SwitchInputMatchesCaseWithDefault_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_SwitchInputMatchesCaseWithDefault_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTest_SwitchInputMatchesCaseWithDefault_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTest_SwitchInputMatchesCaseWithDefault_Test_vtable {
        destroy: CommonOperatorReducerTest_SwitchInputMatchesCaseWithDefault_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorReducerTest_SwitchInputMatchesCaseWithDefault_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorReducerTest_SwitchInputMatchesCaseWithDefault_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorReducerTest_SwitchInputMatchesCaseWithDefault_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorReducerTest::ctor(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorReducerTest_SwitchInputMatchesCaseWithDefault_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Switch
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let sw = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Switch(GraphTest::common(this as *mut GraphTest), 2),
            GraphTest::Int32Constant(this as *mut GraphTest, 1),
            control,
        );
        let if_1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfValue(GraphTest::common(this as *mut GraphTest), 1, 0, branch_hint::kNone),
            sw,
        );
        TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfDefault(GraphTest::common(this as *mut GraphTest), branch_hint::kNone),
            sw,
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
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_2.p(), if_1);
                    t_2.live()
                },
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_3.p(), control);
                    t_3.live()
                },
            );
            MockSpec::<tuple_Matcher_Node_ptr_829d>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_a18a4(
                MockSpec::<tuple_Matcher_Node_ptr_829d>::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                517,
                c"editor".as_ptr(),
                c"Replace(if_1, control)".as_ptr(),
            );
        }
        let r = CommonOperatorReducerTest::Reduce_Editor_ptr(
            this as *mut CommonOperatorReducerTest,
            editor as *mut AdvancedReducer_Editor,
            sw,
            branch_semantics::kMachine,
            MachineOperatorBuilder::kNoFlags,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        519,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, Matcher<*mut Node>);
                rt::temp!(t_9, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_9.p(), {
                    IsDead(t_10.p());
                    t_10.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_9.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        520,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static CommonOperatorReducerTest_SwitchInputMatchesCaseWithDefault_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CommonOperatorReducerTest_SwitchInputMatchesCaseWithDefault_Test_test_info_() {
    *CommonOperatorReducerTest_SwitchInputMatchesCaseWithDefault_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_01a1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SwitchInputMatchesCaseWithDefault".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorReducerTest(),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                509,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                509,
            ),
            unique_ptr_01a1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CommonOperatorReducerTest_SwitchInputMatchesCaseWithDefault_Test>,
                >(TestFactoryImpl::<
                    CommonOperatorReducerTest_SwitchInputMatchesCaseWithDefault_Test,
                >::internal_new_dc2c6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTest_SwitchInputMatchesCaseWithDefault_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorReducerTest::dtor(this as *mut CommonOperatorReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_SwitchInputMatchesDefaultWithCase_Test {
    pub base: CommonOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_SwitchInputMatchesDefaultWithCase_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest_SwitchInputMatchesDefaultWithCase_Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest_SwitchInputMatchesDefaultWithCase_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest_SwitchInputMatchesDefaultWithCase_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest_SwitchInputMatchesDefaultWithCase_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest_SwitchInputMatchesDefaultWithCase_Test),
    pub Setup: unsafe fn(
        *mut CommonOperatorReducerTest_SwitchInputMatchesDefaultWithCase_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_SwitchInputMatchesDefaultWithCase_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTest_SwitchInputMatchesDefaultWithCase_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTest_SwitchInputMatchesDefaultWithCase_Test_vtable {
        destroy: CommonOperatorReducerTest_SwitchInputMatchesDefaultWithCase_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorReducerTest_SwitchInputMatchesDefaultWithCase_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorReducerTest_SwitchInputMatchesDefaultWithCase_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorReducerTest_SwitchInputMatchesDefaultWithCase_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorReducerTest::ctor(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorReducerTest_SwitchInputMatchesDefaultWithCase_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let sw = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Switch(GraphTest::common(this as *mut GraphTest), 2),
            GraphTest::Int32Constant(this as *mut GraphTest, 0),
            control,
        );
        TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfValue(GraphTest::common(this as *mut GraphTest), 1, 0, branch_hint::kNone),
            sw,
        );
        let if_default = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfDefault(GraphTest::common(this as *mut GraphTest), branch_hint::kNone),
            sw,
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
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_2.p(), if_default);
                    t_2.live()
                },
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_3.p(), control);
                    t_3.live()
                },
            );
            MockSpec::<tuple_Matcher_Node_ptr_829d>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_a18a4(
                MockSpec::<tuple_Matcher_Node_ptr_829d>::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                531,
                c"editor".as_ptr(),
                c"Replace(if_default, control)".as_ptr(),
            );
        }
        let r = CommonOperatorReducerTest::Reduce_Editor_ptr(
            this as *mut CommonOperatorReducerTest,
            editor as *mut AdvancedReducer_Editor,
            sw,
            branch_semantics::kMachine,
            MachineOperatorBuilder::kNoFlags,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        533,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, Matcher<*mut Node>);
                rt::temp!(t_9, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_9.p(), {
                    IsDead(t_10.p());
                    t_10.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_9.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        534,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static CommonOperatorReducerTest_SwitchInputMatchesDefaultWithCase_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CommonOperatorReducerTest_SwitchInputMatchesDefaultWithCase_Test_test_info_() {
    *CommonOperatorReducerTest_SwitchInputMatchesDefaultWithCase_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_480b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SwitchInputMatchesDefaultWithCase".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorReducerTest(),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                523,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                523,
            ),
            unique_ptr_480b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CommonOperatorReducerTest_SwitchInputMatchesDefaultWithCase_Test>,
                >(TestFactoryImpl::<
                    CommonOperatorReducerTest_SwitchInputMatchesDefaultWithCase_Test,
                >::internal_new_d5f1a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTest_SwitchInputMatchesDefaultWithCase_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorReducerTest::dtor(this as *mut CommonOperatorReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_SwitchInputMatchesCaseExtraCaseWithDefault_Test {
    pub base: CommonOperatorReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTest_SwitchInputMatchesCaseExtraCaseWithDefault_Test_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest_SwitchInputMatchesCaseExtraCaseWithDefault_Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest_SwitchInputMatchesCaseExtraCaseWithDefault_Test),
    pub SetUp: unsafe fn(*mut CommonOperatorReducerTest_SwitchInputMatchesCaseExtraCaseWithDefault_Test),
    pub TearDown: unsafe fn(*mut CommonOperatorReducerTest_SwitchInputMatchesCaseExtraCaseWithDefault_Test),
    pub TestBody: unsafe fn(*mut CommonOperatorReducerTest_SwitchInputMatchesCaseExtraCaseWithDefault_Test),
    pub Setup: unsafe fn(
        *mut CommonOperatorReducerTest_SwitchInputMatchesCaseExtraCaseWithDefault_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CommonOperatorReducerTest_SwitchInputMatchesCaseExtraCaseWithDefault_Test_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTest_SwitchInputMatchesCaseExtraCaseWithDefault_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorReducerTest_SwitchInputMatchesCaseExtraCaseWithDefault_Test_vtable {
        destroy: CommonOperatorReducerTest_SwitchInputMatchesCaseExtraCaseWithDefault_Test::dtor,
        delete: |p0| unsafe {
            CommonOperatorReducerTest_SwitchInputMatchesCaseExtraCaseWithDefault_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CommonOperatorReducerTest_SwitchInputMatchesCaseExtraCaseWithDefault_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CommonOperatorReducerTest_SwitchInputMatchesCaseExtraCaseWithDefault_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorReducerTest::ctor(this as *mut CommonOperatorReducerTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const CommonOperatorReducerTest_SwitchInputMatchesCaseExtraCaseWithDefault_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let sw = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Switch(GraphTest::common(this as *mut GraphTest), 3),
            GraphTest::Int32Constant(this as *mut GraphTest, 0),
            control,
        );
        let if_0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfValue(GraphTest::common(this as *mut GraphTest), 0, 0, branch_hint::kNone),
            sw,
        );
        TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfValue(GraphTest::common(this as *mut GraphTest), 1, 0, branch_hint::kNone),
            sw,
        );
        TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfDefault(GraphTest::common(this as *mut GraphTest), branch_hint::kNone),
            sw,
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
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_2.p(), if_0);
                    t_2.live()
                },
                {
                    <Matcher<*mut Node>>::ctor_Node_ptr(t_3.p(), control);
                    t_3.live()
                },
            );
            MockSpec::<tuple_Matcher_Node_ptr_829d>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_a18a4(
                MockSpec::<tuple_Matcher_Node_ptr_829d>::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                546,
                c"editor".as_ptr(),
                c"Replace(if_0, control)".as_ptr(),
            );
        }
        let r = CommonOperatorReducerTest::Reduce_Editor_ptr(
            this as *mut CommonOperatorReducerTest,
            editor as *mut AdvancedReducer_Editor,
            sw,
            branch_semantics::kMachine,
            MachineOperatorBuilder::kNoFlags,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        548,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Changed()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, Matcher<*mut Node>);
                rt::temp!(t_9, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_9.p(), {
                    IsDead(t_10.p());
                    t_10.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_9.live(), c"r.replacement()".as_ptr(), &r.replacement());
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                        549,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static CommonOperatorReducerTest_SwitchInputMatchesCaseExtraCaseWithDefault_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_CommonOperatorReducerTest_SwitchInputMatchesCaseExtraCaseWithDefault_Test_test_info_() {
    *CommonOperatorReducerTest_SwitchInputMatchesCaseExtraCaseWithDefault_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_49bb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CommonOperatorReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SwitchInputMatchesCaseExtraCaseWithDefault".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_CommonOperatorReducerTest(),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                537,
            ),
            SuiteApiResolver::<CommonOperatorReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".as_ptr(),
                537,
            ),
            unique_ptr_49bb::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CommonOperatorReducerTest_SwitchInputMatchesCaseExtraCaseWithDefault_Test>,
                >(TestFactoryImpl::<
                    CommonOperatorReducerTest_SwitchInputMatchesCaseExtraCaseWithDefault_Test,
                >::internal_new_6a5c2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CommonOperatorReducerTest_SwitchInputMatchesCaseExtraCaseWithDefault_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonOperatorReducerTest::dtor(this as *mut CommonOperatorReducerTest); }
}
