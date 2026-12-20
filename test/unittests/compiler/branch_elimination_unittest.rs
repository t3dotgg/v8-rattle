// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/branch-elimination-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::codegen::machine_type::{MachineType, machine_representation};
use crate::src::common::globals::branch_hint;
use crate::src::compiler::branch_elimination::BranchElimination;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, branch_semantics};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_reducer::{AdvancedReducer_Editor, GraphReducer, Reducer};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::{MachineOperatorBuilder, MachineOperatorBuilder_AlignmentRequirements};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::{IsBranch, IsDead, IsInt32Constant, IsMerge, IsPhi, IsReturn};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_74d6_712_174d6, __Cr_unique_ptr_a123_3a123, make_unique_ba54, make_unique_dd73, make_unique_f011,
    unique_ptr_6896, unique_ptr_dda7, unique_ptr_f666,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MakePredicateFormatterFromMatcher_Matcher_Node_ptr, PredicateFormatterFromMatcher_Matcher_Node_ptr,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher_MachineRepresentation, Matcher_Node_ptr, Matcher_i32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_BranchEliminationTest, SuiteApiResolver_BranchEliminationTest,
};
use crate::test_::unittests::test_utils::{TestWithNativeContext, TestWithNativeContextAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationTest {
    pub base: GraphTest,
    pub machine_: MachineOperatorBuilder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationTest_vtable {
    pub destroy: unsafe fn(*mut BranchEliminationTest),
    pub delete: unsafe fn(*mut BranchEliminationTest),
    pub SetUp: unsafe fn(*mut BranchEliminationTest),
    pub TearDown: unsafe fn(*mut BranchEliminationTest),
    pub TestBody: unsafe fn(*mut BranchEliminationTest),
    pub Setup: unsafe fn(*mut BranchEliminationTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchEliminationTest_VTABLE: rt::Const<(rt::VTable<BranchEliminationTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BranchEliminationTest_vtable {
            destroy: BranchEliminationTest::dtor,
            delete: |p0| unsafe {
                BranchEliminationTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BranchEliminationTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphTest::dtor(this as *mut GraphTest); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphTest::ctor(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) = &raw const BranchEliminationTest_VTABLE.0.0.slots as *const rt::Table;
        MachineOperatorBuilder::ctor(
            &raw mut (*this).machine_,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
    }

    #[inline]
    pub unsafe fn machine(this: *mut Self) -> *mut MachineOperatorBuilder { &raw mut (*this).machine_ }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self) {
        let mut javascript = rt::room!(JSOperatorBuilder);
        JSOperatorBuilder::ctor(
            &raw mut javascript,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        rt::large!(jsgraph, JSGraph);
        JSGraph::ctor(
            jsgraph,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            &raw mut javascript,
            std::ptr::null_mut::<SimplifiedOperatorBuilder>(),
            Self::machine(this),
        );
        let _jsgraph = rt::guard(jsgraph);
        rt::large!(graph_reducer, GraphReducer);
        GraphReducer::ctor(
            graph_reducer,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
            GraphTest::broker(this as *mut GraphTest),
            MachineGraph::Dead(jsgraph as *mut MachineGraph),
            std::ptr::null_mut::<ObserveNodeManager>(),
        );
        let _graph_reducer = rt::guard(graph_reducer);
        let mut branch_condition_elimination = rt::room!(BranchElimination);
        BranchElimination::ctor(
            &raw mut branch_condition_elimination,
            graph_reducer as *mut AdvancedReducer_Editor,
            jsgraph,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            BranchElimination::kLATE,
        );
        let _branch_condition_elimination = rt::guard(&raw mut branch_condition_elimination);
        GraphReducer::AddReducer(graph_reducer, &raw mut branch_condition_elimination as *mut Reducer);
        GraphReducer::ReduceGraph(graph_reducer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationTest_NestedBranchSameTrue_Test {
    pub base: BranchEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationTest_NestedBranchSameTrue_Test_vtable {
    pub destroy: unsafe fn(*mut BranchEliminationTest_NestedBranchSameTrue_Test),
    pub delete: unsafe fn(*mut BranchEliminationTest_NestedBranchSameTrue_Test),
    pub SetUp: unsafe fn(*mut BranchEliminationTest_NestedBranchSameTrue_Test),
    pub TearDown: unsafe fn(*mut BranchEliminationTest_NestedBranchSameTrue_Test),
    pub TestBody: unsafe fn(*mut BranchEliminationTest_NestedBranchSameTrue_Test),
    pub Setup:
        unsafe fn(*mut BranchEliminationTest_NestedBranchSameTrue_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchEliminationTest_NestedBranchSameTrue_Test_VTABLE: rt::Const<(
    rt::VTable<BranchEliminationTest_NestedBranchSameTrue_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchEliminationTest_NestedBranchSameTrue_Test_vtable {
        destroy: BranchEliminationTest_NestedBranchSameTrue_Test::dtor,
        delete: |p0| unsafe {
            BranchEliminationTest_NestedBranchSameTrue_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchEliminationTest_NestedBranchSameTrue_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchEliminationTest_NestedBranchSameTrue_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BranchEliminationTest::ctor(this as *mut BranchEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const BranchEliminationTest_NestedBranchSameTrue_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // { return (x ? (x ? 1 : 2) : 3; }
        // should be reduced to
        // { return (x ? 1 : 3; }
        let condition = GraphTest::Parameter(this as *mut GraphTest, 0);
        let outer_branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Branch(
                GraphTest::common(this as *mut GraphTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            condition,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let outer_if_true = TFGraph::NewNode_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
            outer_branch,
        );
        let inner_branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Branch(
                GraphTest::common(this as *mut GraphTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            condition,
            outer_if_true,
        );
        let inner_if_true = TFGraph::NewNode_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
            inner_branch,
        );
        let inner_if_false = TFGraph::NewNode_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
            inner_branch,
        );
        let inner_merge = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
            inner_if_true,
            inner_if_false,
        );
        let inner_phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Phi(GraphTest::common(this as *mut GraphTest), machine_representation::kWord32, 2),
            GraphTest::Int32Constant(this as *mut GraphTest, 1),
            GraphTest::Int32Constant(this as *mut GraphTest, 2),
            inner_merge,
        );
        let outer_if_false = TFGraph::NewNode_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
            outer_branch,
        );
        let outer_merge = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
            inner_merge,
            outer_if_false,
        );
        let outer_phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Phi(GraphTest::common(this as *mut GraphTest), machine_representation::kWord32, 2),
            inner_phi,
            GraphTest::Int32Constant(this as *mut GraphTest, 3),
            outer_merge,
        );
        let zero = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Int32Constant(GraphTest::common(this as *mut GraphTest), 0),
        );
        let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Return(GraphTest::common(this as *mut GraphTest), 1),
            zero,
            outer_phi,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            outer_merge,
        );
        TFGraph::SetEnd(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::NewNode_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::End(GraphTest::common(this as *mut GraphTest), 1),
                ret_,
            ),
        );
        BranchEliminationTest::Reduce(this as *mut BranchEliminationTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_3, Matcher_Node_ptr);
                rt::temp!(t_4, Matcher_Node_ptr);
                rt::temp!(t_2, Matcher_Node_ptr);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_1.p(), {
                    IsBranch(
                        t_2.p(),
                        {
                            Matcher_Node_ptr::ctor(t_3.p(), condition);
                            t_3.live()
                        },
                        {
                            Matcher_Node_ptr::ctor(t_4.p(), TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
                            t_4.live()
                        },
                    );
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::call_Node_ptr(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"outer_branch".as_ptr(),
                    &raw const outer_branch,
                );
            }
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
                        c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, Matcher_MachineRepresentation);
                rt::temp!(t_12, Matcher_i32);
                rt::temp!(t_11, Matcher_Node_ptr);
                rt::temp!(t_14, Matcher_i32);
                rt::temp!(t_13, Matcher_Node_ptr);
                rt::temp!(t_16, Matcher_Node_ptr);
                rt::temp!(t_17, Matcher_Node_ptr);
                rt::temp!(t_15, Matcher_Node_ptr);
                rt::temp!(t_9, Matcher_Node_ptr);
                rt::temp!(t_8, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_8.p(), {
                    IsPhi(
                        t_9.p(),
                        {
                            Matcher_MachineRepresentation::ctor(t_10.p(), machine_representation::kWord32);
                            t_10.live()
                        },
                        {
                            IsInt32Constant(t_11.p(), {
                                Matcher_i32::ctor(t_12.p(), 1);
                                t_12.live()
                            });
                            t_11.live()
                        },
                        {
                            IsInt32Constant(t_13.p(), {
                                Matcher_i32::ctor(t_14.p(), 2);
                                t_14.live()
                            });
                            t_13.live()
                        },
                        {
                            IsMerge(
                                t_15.p(),
                                {
                                    Matcher_Node_ptr::ctor(t_16.p(), outer_if_true);
                                    t_16.live()
                                },
                                {
                                    IsDead(t_17.p());
                                    t_17.live()
                                },
                            );
                            t_15.live()
                        },
                    );
                    t_9.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::call_Node_ptr(
                    &raw mut gtest_ar,
                    t_8.live(),
                    c"inner_phi".as_ptr(),
                    &raw const inner_phi,
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
    }
}

pub static BranchEliminationTest_NestedBranchSameTrue_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BranchEliminationTest_NestedBranchSameTrue_Test_test_info_() {
    *BranchEliminationTest_NestedBranchSameTrue_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f666);
        string::ctor_0(t_1.p(), c"BranchEliminationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NestedBranchSameTrue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    41,
                );
                t_2.live()
            },
            GetTypeId_BranchEliminationTest(),
            SuiteApiResolver_BranchEliminationTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver_BranchEliminationTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                41,
            ),
            unique_ptr_f666::release({
                *t_4.p() = __Cr_make_unique_74d6_712_174d6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchEliminationTest_NestedBranchSameTrue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BranchEliminationTest::dtor(this as *mut BranchEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationTest_NestedBranchSameFalse_Test {
    pub base: BranchEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationTest_NestedBranchSameFalse_Test_vtable {
    pub destroy: unsafe fn(*mut BranchEliminationTest_NestedBranchSameFalse_Test),
    pub delete: unsafe fn(*mut BranchEliminationTest_NestedBranchSameFalse_Test),
    pub SetUp: unsafe fn(*mut BranchEliminationTest_NestedBranchSameFalse_Test),
    pub TearDown: unsafe fn(*mut BranchEliminationTest_NestedBranchSameFalse_Test),
    pub TestBody: unsafe fn(*mut BranchEliminationTest_NestedBranchSameFalse_Test),
    pub Setup:
        unsafe fn(*mut BranchEliminationTest_NestedBranchSameFalse_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchEliminationTest_NestedBranchSameFalse_Test_VTABLE: rt::Const<(
    rt::VTable<BranchEliminationTest_NestedBranchSameFalse_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchEliminationTest_NestedBranchSameFalse_Test_vtable {
        destroy: BranchEliminationTest_NestedBranchSameFalse_Test::dtor,
        delete: |p0| unsafe {
            BranchEliminationTest_NestedBranchSameFalse_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchEliminationTest_NestedBranchSameFalse_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchEliminationTest_NestedBranchSameFalse_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BranchEliminationTest::ctor(this as *mut BranchEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const BranchEliminationTest_NestedBranchSameFalse_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // { return (x ? 1 : (x ? 2 : 3); }
        // should be reduced to
        // { return (x ? 1 : 3; }
        let condition = GraphTest::Parameter(this as *mut GraphTest, 0);
        let outer_branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Branch(
                GraphTest::common(this as *mut GraphTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            condition,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let outer_if_true = TFGraph::NewNode_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
            outer_branch,
        );
        let outer_if_false = TFGraph::NewNode_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
            outer_branch,
        );
        let inner_branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Branch(
                GraphTest::common(this as *mut GraphTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            condition,
            outer_if_false,
        );
        let inner_if_true = TFGraph::NewNode_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
            inner_branch,
        );
        let inner_if_false = TFGraph::NewNode_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
            inner_branch,
        );
        let inner_merge = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
            inner_if_true,
            inner_if_false,
        );
        let inner_phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Phi(GraphTest::common(this as *mut GraphTest), machine_representation::kWord32, 2),
            GraphTest::Int32Constant(this as *mut GraphTest, 2),
            GraphTest::Int32Constant(this as *mut GraphTest, 3),
            inner_merge,
        );
        let outer_merge = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
            outer_if_true,
            inner_merge,
        );
        let outer_phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Phi(GraphTest::common(this as *mut GraphTest), machine_representation::kWord32, 2),
            GraphTest::Int32Constant(this as *mut GraphTest, 1),
            inner_phi,
            outer_merge,
        );
        let zero = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Int32Constant(GraphTest::common(this as *mut GraphTest), 0),
        );
        let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Return(GraphTest::common(this as *mut GraphTest), 1),
            zero,
            outer_phi,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            outer_merge,
        );
        TFGraph::SetEnd(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::NewNode_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::End(GraphTest::common(this as *mut GraphTest), 1),
                ret_,
            ),
        );
        BranchEliminationTest::Reduce(this as *mut BranchEliminationTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_3, Matcher_Node_ptr);
                rt::temp!(t_4, Matcher_Node_ptr);
                rt::temp!(t_2, Matcher_Node_ptr);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_1.p(), {
                    IsBranch(
                        t_2.p(),
                        {
                            Matcher_Node_ptr::ctor(t_3.p(), condition);
                            t_3.live()
                        },
                        {
                            Matcher_Node_ptr::ctor(t_4.p(), TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
                            t_4.live()
                        },
                    );
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::call_Node_ptr(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"outer_branch".as_ptr(),
                    &raw const outer_branch,
                );
            }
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
                        c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, Matcher_MachineRepresentation);
                rt::temp!(t_12, Matcher_i32);
                rt::temp!(t_11, Matcher_Node_ptr);
                rt::temp!(t_14, Matcher_i32);
                rt::temp!(t_13, Matcher_Node_ptr);
                rt::temp!(t_16, Matcher_Node_ptr);
                rt::temp!(t_17, Matcher_Node_ptr);
                rt::temp!(t_15, Matcher_Node_ptr);
                rt::temp!(t_9, Matcher_Node_ptr);
                rt::temp!(t_8, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_8.p(), {
                    IsPhi(
                        t_9.p(),
                        {
                            Matcher_MachineRepresentation::ctor(t_10.p(), machine_representation::kWord32);
                            t_10.live()
                        },
                        {
                            IsInt32Constant(t_11.p(), {
                                Matcher_i32::ctor(t_12.p(), 2);
                                t_12.live()
                            });
                            t_11.live()
                        },
                        {
                            IsInt32Constant(t_13.p(), {
                                Matcher_i32::ctor(t_14.p(), 3);
                                t_14.live()
                            });
                            t_13.live()
                        },
                        {
                            IsMerge(
                                t_15.p(),
                                {
                                    IsDead(t_16.p());
                                    t_16.live()
                                },
                                {
                                    Matcher_Node_ptr::ctor(t_17.p(), outer_if_false);
                                    t_17.live()
                                },
                            );
                            t_15.live()
                        },
                    );
                    t_9.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::call_Node_ptr(
                    &raw mut gtest_ar,
                    t_8.live(),
                    c"inner_phi".as_ptr(),
                    &raw const inner_phi,
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
    }
}

pub static BranchEliminationTest_NestedBranchSameFalse_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BranchEliminationTest_NestedBranchSameFalse_Test_test_info_() {
    *BranchEliminationTest_NestedBranchSameFalse_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6896);
        string::ctor_0(t_1.p(), c"BranchEliminationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NestedBranchSameFalse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    81,
                );
                t_2.live()
            },
            GetTypeId_BranchEliminationTest(),
            SuiteApiResolver_BranchEliminationTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver_BranchEliminationTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                81,
            ),
            unique_ptr_6896::release({
                *t_4.p() = make_unique_dd73();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchEliminationTest_NestedBranchSameFalse_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BranchEliminationTest::dtor(this as *mut BranchEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationTest_BranchAfterDiamond_Test {
    pub base: BranchEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationTest_BranchAfterDiamond_Test_vtable {
    pub destroy: unsafe fn(*mut BranchEliminationTest_BranchAfterDiamond_Test),
    pub delete: unsafe fn(*mut BranchEliminationTest_BranchAfterDiamond_Test),
    pub SetUp: unsafe fn(*mut BranchEliminationTest_BranchAfterDiamond_Test),
    pub TearDown: unsafe fn(*mut BranchEliminationTest_BranchAfterDiamond_Test),
    pub TestBody: unsafe fn(*mut BranchEliminationTest_BranchAfterDiamond_Test),
    pub Setup: unsafe fn(*mut BranchEliminationTest_BranchAfterDiamond_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchEliminationTest_BranchAfterDiamond_Test_VTABLE: rt::Const<(
    rt::VTable<BranchEliminationTest_BranchAfterDiamond_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchEliminationTest_BranchAfterDiamond_Test_vtable {
        destroy: BranchEliminationTest_BranchAfterDiamond_Test::dtor,
        delete: |p0| unsafe {
            BranchEliminationTest_BranchAfterDiamond_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchEliminationTest_BranchAfterDiamond_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchEliminationTest_BranchAfterDiamond_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BranchEliminationTest::ctor(this as *mut BranchEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const BranchEliminationTest_BranchAfterDiamond_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // { var y = x ? 1 : 2; return y + x ? 3 : 4; }
        // second branch's condition should be replaced with a phi.
        let condition = GraphTest::Parameter(this as *mut GraphTest, 0);
        let branch1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Branch(
                GraphTest::common(this as *mut GraphTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            condition,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let if_true1 = TFGraph::NewNode_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
            branch1,
        );
        let if_false1 = TFGraph::NewNode_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
            branch1,
        );
        let merge1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
            if_true1,
            if_false1,
        );
        let phi1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Phi(GraphTest::common(this as *mut GraphTest), machine_representation::kWord32, 2),
            GraphTest::Int32Constant(this as *mut GraphTest, 1),
            GraphTest::Int32Constant(this as *mut GraphTest, 2),
            merge1,
        );
        // Second branch use the same condition.
        let branch2 = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Branch(
                GraphTest::common(this as *mut GraphTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            condition,
            merge1,
        );
        let if_true2 = TFGraph::NewNode_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
            branch2,
        );
        let if_false2 = TFGraph::NewNode_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
            branch2,
        );
        let merge2 = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
            if_true2,
            if_false2,
        );
        let phi2 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Phi(GraphTest::common(this as *mut GraphTest), machine_representation::kWord32, 2),
            GraphTest::Int32Constant(this as *mut GraphTest, 3),
            GraphTest::Int32Constant(this as *mut GraphTest, 4),
            merge1,
        );
        let add = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::Int32Add(BranchEliminationTest::machine(this as *mut BranchEliminationTest)),
            phi1,
            phi2,
        );
        let zero = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Int32Constant(GraphTest::common(this as *mut GraphTest), 0),
        );
        let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Return(GraphTest::common(this as *mut GraphTest), 1),
            zero,
            add,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            merge2,
        );
        TFGraph::SetEnd(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::NewNode_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::End(GraphTest::common(this as *mut GraphTest), 1),
                ret_,
            ),
        );
        BranchEliminationTest::Reduce(this as *mut BranchEliminationTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_4, Matcher_MachineRepresentation);
                rt::temp!(t_6, Matcher_i32);
                rt::temp!(t_5, Matcher_Node_ptr);
                rt::temp!(t_8, Matcher_i32);
                rt::temp!(t_7, Matcher_Node_ptr);
                rt::temp!(t_9, Matcher_Node_ptr);
                rt::temp!(t_3, Matcher_Node_ptr);
                rt::temp!(t_10, Matcher_Node_ptr);
                rt::temp!(t_2, Matcher_Node_ptr);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_1.p(), {
                    IsBranch(
                        t_2.p(),
                        {
                            IsPhi(
                                t_3.p(),
                                {
                                    Matcher_MachineRepresentation::ctor(t_4.p(), machine_representation::kWord32);
                                    t_4.live()
                                },
                                {
                                    IsInt32Constant(t_5.p(), {
                                        Matcher_i32::ctor(t_6.p(), 1);
                                        t_6.live()
                                    });
                                    t_5.live()
                                },
                                {
                                    IsInt32Constant(t_7.p(), {
                                        Matcher_i32::ctor(t_8.p(), 0);
                                        t_8.live()
                                    });
                                    t_7.live()
                                },
                                {
                                    Matcher_Node_ptr::ctor(t_9.p(), merge1);
                                    t_9.live()
                                },
                            );
                            t_3.live()
                        },
                        {
                            Matcher_Node_ptr::ctor(t_10.p(), merge1);
                            t_10.live()
                        },
                    );
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::call_Node_ptr(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"branch2".as_ptr(),
                    &raw const branch2,
                );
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
                        c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static BranchEliminationTest_BranchAfterDiamond_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BranchEliminationTest_BranchAfterDiamond_Test_test_info_() {
    *BranchEliminationTest_BranchAfterDiamond_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dda7);
        string::ctor_0(t_1.p(), c"BranchEliminationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchAfterDiamond".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    122,
                );
                t_2.live()
            },
            GetTypeId_BranchEliminationTest(),
            SuiteApiResolver_BranchEliminationTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                122,
            ),
            SuiteApiResolver_BranchEliminationTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                122,
            ),
            unique_ptr_dda7::release({
                *t_4.p() = make_unique_f011();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchEliminationTest_BranchAfterDiamond_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BranchEliminationTest::dtor(this as *mut BranchEliminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationTest_BranchInsideLoopSame_Test {
    pub base: BranchEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchEliminationTest_BranchInsideLoopSame_Test_vtable {
    pub destroy: unsafe fn(*mut BranchEliminationTest_BranchInsideLoopSame_Test),
    pub delete: unsafe fn(*mut BranchEliminationTest_BranchInsideLoopSame_Test),
    pub SetUp: unsafe fn(*mut BranchEliminationTest_BranchInsideLoopSame_Test),
    pub TearDown: unsafe fn(*mut BranchEliminationTest_BranchInsideLoopSame_Test),
    pub TestBody: unsafe fn(*mut BranchEliminationTest_BranchInsideLoopSame_Test),
    pub Setup:
        unsafe fn(*mut BranchEliminationTest_BranchInsideLoopSame_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BranchEliminationTest_BranchInsideLoopSame_Test_VTABLE: rt::Const<(
    rt::VTable<BranchEliminationTest_BranchInsideLoopSame_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchEliminationTest_BranchInsideLoopSame_Test_vtable {
        destroy: BranchEliminationTest_BranchInsideLoopSame_Test::dtor,
        delete: |p0| unsafe {
            BranchEliminationTest_BranchInsideLoopSame_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BranchEliminationTest_BranchInsideLoopSame_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BranchEliminationTest_BranchInsideLoopSame_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BranchEliminationTest::ctor(this as *mut BranchEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const BranchEliminationTest_BranchInsideLoopSame_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let condition = GraphTest::Parameter(this as *mut GraphTest, 0);
        let outer_branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Branch(
                GraphTest::common(this as *mut GraphTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            condition,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let outer_if_true = TFGraph::NewNode_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
            outer_branch,
        );
        let loop_ = TFGraph::NewNode_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Loop(GraphTest::common(this as *mut GraphTest), 1, &FeedbackSource::new()),
            outer_if_true,
        );
        let effect = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::EffectPhi(GraphTest::common(this as *mut GraphTest), 1),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            loop_,
        );
        let inner_branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Branch(
                GraphTest::common(this as *mut GraphTest),
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            condition,
            loop_,
        );
        let inner_if_true = TFGraph::NewNode_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfTrue(GraphTest::common(this as *mut GraphTest)),
            inner_branch,
        );
        let zero = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Int32Constant(GraphTest::common(this as *mut GraphTest), 0),
        );
        let ret1 = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Return(GraphTest::common(this as *mut GraphTest), 1),
            zero,
            GraphTest::Int32Constant(this as *mut GraphTest, 2),
            effect,
            inner_if_true,
        );
        let inner_if_false = TFGraph::NewNode_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
            inner_branch,
        );
        Node::AppendInput(
            loop_,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            inner_if_false,
        );
        NodeProperties::ChangeOp(
            loop_,
            CommonOperatorBuilder::Loop(GraphTest::common(this as *mut GraphTest), 2, &FeedbackSource::new()),
        );
        Node::InsertInput(
            effect,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            1,
            effect,
        );
        NodeProperties::ChangeOp(
            effect,
            CommonOperatorBuilder::EffectPhi(GraphTest::common(this as *mut GraphTest), 2),
        );
        let outer_if_false = TFGraph::NewNode_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::IfFalse(GraphTest::common(this as *mut GraphTest)),
            outer_branch,
        );
        let outer_merge = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Merge(GraphTest::common(this as *mut GraphTest), 2),
            loop_,
            outer_if_false,
        );
        let outer_ephi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::EffectPhi(GraphTest::common(this as *mut GraphTest), 2),
            effect,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            outer_merge,
        );
        let ret2 = TFGraph::NewNode_Node_ptr_7d0a(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Return(GraphTest::common(this as *mut GraphTest), 1),
            zero,
            GraphTest::Int32Constant(this as *mut GraphTest, 1),
            outer_ephi,
            outer_merge,
        );
        let terminate = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Terminate(GraphTest::common(this as *mut GraphTest)),
            effect,
            loop_,
        );
        TFGraph::SetEnd(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::End(GraphTest::common(this as *mut GraphTest), 3),
                ret1,
                ret2,
                terminate,
            ),
        );
        BranchEliminationTest::Reduce(this as *mut BranchEliminationTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_3, Matcher_Node_ptr);
                rt::temp!(t_4, Matcher_Node_ptr);
                rt::temp!(t_2, Matcher_Node_ptr);
                rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_1.p(), {
                    IsBranch(
                        t_2.p(),
                        {
                            Matcher_Node_ptr::ctor(t_3.p(), condition);
                            t_3.live()
                        },
                        {
                            Matcher_Node_ptr::ctor(t_4.p(), TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
                            t_4.live()
                        },
                    );
                    t_2.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::call_Node_ptr(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"outer_branch".as_ptr(),
                    &raw const outer_branch,
                );
            }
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
                        c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                        202,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_11, Matcher_i32);
                rt::temp!(t_10, Matcher_Node_ptr);
                rt::temp!(t_12, Matcher_Node_ptr);
                rt::temp!(t_13, Matcher_Node_ptr);
                rt::temp!(t_9, Matcher_Node_ptr);
                rt::temp!(t_8, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_8.p(), {
                    IsReturn(
                        t_9.p(),
                        {
                            IsInt32Constant(t_10.p(), {
                                Matcher_i32::ctor(t_11.p(), 2);
                                t_11.live()
                            });
                            t_10.live()
                        },
                        {
                            Matcher_Node_ptr::ctor(t_12.p(), effect);
                            t_12.live()
                        },
                        {
                            Matcher_Node_ptr::ctor(t_13.p(), loop_);
                            t_13.live()
                        },
                    );
                    t_9.live()
                });
                PredicateFormatterFromMatcher_Matcher_Node_ptr::call_Node_ptr(
                    &raw mut gtest_ar,
                    t_8.live(),
                    c"ret1".as_ptr(),
                    &raw const ret1,
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                        203,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static BranchEliminationTest_BranchInsideLoopSame_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BranchEliminationTest_BranchInsideLoopSame_Test_test_info_() {
    *BranchEliminationTest_BranchInsideLoopSame_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a123_3a123);
        string::ctor_0(t_1.p(), c"BranchEliminationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BranchInsideLoopSame".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    159,
                );
                t_2.live()
            },
            GetTypeId_BranchEliminationTest(),
            SuiteApiResolver_BranchEliminationTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                159,
            ),
            SuiteApiResolver_BranchEliminationTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/branch-elimination-unittest.cc".as_ptr(),
                159,
            ),
            __Cr_unique_ptr_a123_3a123::release({
                *t_4.p() = make_unique_ba54();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BranchEliminationTest_BranchInsideLoopSame_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BranchEliminationTest::dtor(this as *mut BranchEliminationTest); }
}
