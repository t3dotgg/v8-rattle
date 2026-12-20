// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/graph-trimmer-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_6c0a, unique_ptr_6d4d, unique_ptr_9030, unique_ptr_cf3e,
};
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_tuple_39ed7, tuple_Node_ptr_Node_ptr};
use crate::src::base::flags::Flags;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::graph_trimmer::GraphTrimmer;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAre_mutrtcvoid, UnorderedElementsAre_Node_ptr_Node_ptr,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_GraphTrimmerTest;
use crate::test_::unittests::test_utils::TestWithNativeContextAndZone;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAre, ElementsAreMatcher, PredicateFormatterFromMatcher, PredicateFormatterFromMatcher_3f99,
    PredicateFormatterFromMatcher_efc4, UnorderedElementsAreMatcher,
    internal_MakePredicateFormatterFromMatcher_T_1737_827cb,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmerTest {
    pub base: GraphTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmerTest_vtable {
    pub destroy: unsafe fn(*mut GraphTrimmerTest),
    pub delete: unsafe fn(*mut GraphTrimmerTest),
    pub SetUp: unsafe fn(*mut GraphTrimmerTest),
    pub TearDown: unsafe fn(*mut GraphTrimmerTest),
    pub TestBody: unsafe fn(*mut GraphTrimmerTest),
    pub Setup: unsafe fn(*mut GraphTrimmerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphTrimmerTest_VTABLE: rt::Const<(rt::VTable<GraphTrimmerTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphTrimmerTest_vtable {
        destroy: GraphTrimmerTest::dtor,
        delete: |p0| unsafe {
            GraphTrimmerTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GraphTrimmerTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphTest::dtor(this as *mut GraphTest); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphTest::ctor(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) = &raw const GraphTrimmerTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn TrimGraph_Node_ptr(this: *mut Self, root: *mut Node) {
        let roots: [*mut Node; 1] = [root];
        rt::local!(trimmer, GraphTrimmer);
        GraphTrimmer::ctor(
            trimmer,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            GraphTest::graph(this as *mut GraphTest),
        );
        let _trimmer = rt::guard(trimmer);
        GraphTrimmer::TrimGraph_const_Node_ptr_ptr(
            trimmer,
            &raw const roots[0],
            (&raw const roots as *const *mut Node).add(rt::len(&raw const roots)),
        );
    }

    #[inline]
    pub unsafe fn TrimGraph(this: *mut Self) {
        rt::local!(trimmer, GraphTrimmer);
        GraphTrimmer::ctor(
            trimmer,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            GraphTest::graph(this as *mut GraphTest),
        );
        let _trimmer = rt::guard(trimmer);
        GraphTrimmer::TrimGraph(trimmer);
    }
}

pub static kDead0: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_kDead0() {
    Operator::ctor(
        kDead0.start(),
        IrOpcode::kDead as u16,
        <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
        c"Dead0".as_ptr(),
        0,
        0,
        1,
        0,
        0,
        0,
    );
}

pub static kLive0: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_kLive0() {
    Operator::ctor(
        kLive0.start(),
        IrOpcode::kDead as u16,
        <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
        c"Live0".as_ptr(),
        0,
        0,
        1,
        0,
        0,
        1,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmerTest_Empty_Test {
    pub base: GraphTrimmerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmerTest_Empty_Test_vtable {
    pub destroy: unsafe fn(*mut GraphTrimmerTest_Empty_Test),
    pub delete: unsafe fn(*mut GraphTrimmerTest_Empty_Test),
    pub SetUp: unsafe fn(*mut GraphTrimmerTest_Empty_Test),
    pub TearDown: unsafe fn(*mut GraphTrimmerTest_Empty_Test),
    pub TestBody: unsafe fn(*mut GraphTrimmerTest_Empty_Test),
    pub Setup: unsafe fn(*mut GraphTrimmerTest_Empty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphTrimmerTest_Empty_Test_VTABLE: rt::Const<(rt::VTable<GraphTrimmerTest_Empty_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GraphTrimmerTest_Empty_Test_vtable {
            destroy: GraphTrimmerTest_Empty_Test::dtor,
            delete: |p0| unsafe {
                GraphTrimmerTest_Empty_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: GraphTrimmerTest_Empty_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl GraphTrimmerTest_Empty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphTrimmerTest::ctor(this as *mut GraphTrimmerTest);
        *(this as *mut *const rt::Table) = &raw const GraphTrimmerTest_Empty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let start = TFGraph::NewNode(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Start(GraphTest::common(this as *mut GraphTest), 0),
        );
        let end = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::End(GraphTest::common(this as *mut GraphTest), 1),
            start,
        );
        TFGraph::SetStart(GraphTest::graph(this as *mut GraphTest), start);
        TFGraph::SetEnd(GraphTest::graph(this as *mut GraphTest), end);
        GraphTrimmerTest::TrimGraph(this as *mut GraphTrimmerTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"end".as_ptr(),
                c"graph()->end()".as_ptr(),
                &raw const end,
                &TFGraph::end(GraphTest::graph(this as *mut GraphTest)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"graph()->start()".as_ptr(),
                &raw const start,
                &TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"end->InputAt(0)".as_ptr(),
                &raw const start,
                &Node::InputAt(end, 0),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static GraphTrimmerTest_Empty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GraphTrimmerTest_Empty_Test_test_info_() {
    *GraphTrimmerTest_Empty_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_6d4d);
            <basic_string<i8>>::ctor_0(t_1.p(), c"GraphTrimmerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Empty".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        43,
                    );
                    t_2.live()
                },
                GetTypeId_GraphTrimmerTest(),
                SuiteApiResolver::<GraphTrimmerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                    43,
                ),
                SuiteApiResolver::<GraphTrimmerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                    43,
                ),
                unique_ptr_6d4d::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<GraphTrimmerTest_Empty_Test>>(
                        TestFactoryImpl::<GraphTrimmerTest_Empty_Test>::internal_new_8c0e66d031769363(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl GraphTrimmerTest_Empty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphTrimmerTest::dtor(this as *mut GraphTrimmerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmerTest_DeadUseOfStart_Test {
    pub base: GraphTrimmerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmerTest_DeadUseOfStart_Test_vtable {
    pub destroy: unsafe fn(*mut GraphTrimmerTest_DeadUseOfStart_Test),
    pub delete: unsafe fn(*mut GraphTrimmerTest_DeadUseOfStart_Test),
    pub SetUp: unsafe fn(*mut GraphTrimmerTest_DeadUseOfStart_Test),
    pub TearDown: unsafe fn(*mut GraphTrimmerTest_DeadUseOfStart_Test),
    pub TestBody: unsafe fn(*mut GraphTrimmerTest_DeadUseOfStart_Test),
    pub Setup: unsafe fn(*mut GraphTrimmerTest_DeadUseOfStart_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphTrimmerTest_DeadUseOfStart_Test_VTABLE: rt::Const<(
    rt::VTable<GraphTrimmerTest_DeadUseOfStart_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphTrimmerTest_DeadUseOfStart_Test_vtable {
        destroy: GraphTrimmerTest_DeadUseOfStart_Test::dtor,
        delete: |p0| unsafe {
            GraphTrimmerTest_DeadUseOfStart_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GraphTrimmerTest_DeadUseOfStart_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GraphTrimmerTest_DeadUseOfStart_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphTrimmerTest::ctor(this as *mut GraphTrimmerTest);
        *(this as *mut *const rt::Table) =
            &raw const GraphTrimmerTest_DeadUseOfStart_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let dead0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            kDead0.p(),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::SetEnd(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::End(GraphTest::common(this as *mut GraphTest), 1),
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            ),
        );
        GraphTrimmerTest::TrimGraph(this as *mut GraphTrimmerTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_efc4::internal_call_Inputs_i8_ptr_Inputs_ref_const_1693_86a72(
                &raw mut gtest_ar,
                &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<
                    ElementsAreMatcher<__Cr_tuple_39ed7<*mut rt::c_void>>,
                >(ElementsAre_mutrtcvoid(&std::ptr::null_mut::<rt::c_void>())),
                c"dead0->inputs()".as_ptr(),
                &Node::inputs(dead0),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_3f99::internal_call_Uses_i8_ptr_Uses_ref_const_1693_7642c(
                &raw mut gtest_ar,
                &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<
                    ElementsAreMatcher<__Cr_tuple_39ed7<*mut Node>>,
                >(ElementsAre::<*mut Node>(TFGraph::end(GraphTest::graph(this as *mut GraphTest)))),
                c"graph()->start()->uses()".as_ptr(),
                &Node::uses(TFGraph::start(GraphTest::graph(this as *mut GraphTest))),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static GraphTrimmerTest_DeadUseOfStart_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GraphTrimmerTest_DeadUseOfStart_Test_test_info_() {
    *GraphTrimmerTest_DeadUseOfStart_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cf3e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GraphTrimmerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeadUseOfStart".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    55,
                );
                t_2.live()
            },
            GetTypeId_GraphTrimmerTest(),
            SuiteApiResolver::<GraphTrimmerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolver::<GraphTrimmerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                55,
            ),
            unique_ptr_cf3e::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<GraphTrimmerTest_DeadUseOfStart_Test>>(TestFactoryImpl::<
                        GraphTrimmerTest_DeadUseOfStart_Test,
                    >::internal_new_cbdb1(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphTrimmerTest_DeadUseOfStart_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphTrimmerTest::dtor(this as *mut GraphTrimmerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmerTest_DeadAndLiveUsesOfStart_Test {
    pub base: GraphTrimmerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmerTest_DeadAndLiveUsesOfStart_Test_vtable {
    pub destroy: unsafe fn(*mut GraphTrimmerTest_DeadAndLiveUsesOfStart_Test),
    pub delete: unsafe fn(*mut GraphTrimmerTest_DeadAndLiveUsesOfStart_Test),
    pub SetUp: unsafe fn(*mut GraphTrimmerTest_DeadAndLiveUsesOfStart_Test),
    pub TearDown: unsafe fn(*mut GraphTrimmerTest_DeadAndLiveUsesOfStart_Test),
    pub TestBody: unsafe fn(*mut GraphTrimmerTest_DeadAndLiveUsesOfStart_Test),
    pub Setup: unsafe fn(*mut GraphTrimmerTest_DeadAndLiveUsesOfStart_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphTrimmerTest_DeadAndLiveUsesOfStart_Test_VTABLE: rt::Const<(
    rt::VTable<GraphTrimmerTest_DeadAndLiveUsesOfStart_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphTrimmerTest_DeadAndLiveUsesOfStart_Test_vtable {
        destroy: GraphTrimmerTest_DeadAndLiveUsesOfStart_Test::dtor,
        delete: |p0| unsafe {
            GraphTrimmerTest_DeadAndLiveUsesOfStart_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GraphTrimmerTest_DeadAndLiveUsesOfStart_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GraphTrimmerTest_DeadAndLiveUsesOfStart_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphTrimmerTest::ctor(this as *mut GraphTrimmerTest);
        *(this as *mut *const rt::Table) =
            &raw const GraphTrimmerTest_DeadAndLiveUsesOfStart_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let dead0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            kDead0.p(),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let live0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            kLive0.p(),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::SetEnd(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::End(GraphTest::common(this as *mut GraphTest), 1),
                live0,
            ),
        );
        GraphTrimmerTest::TrimGraph(this as *mut GraphTrimmerTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_efc4::internal_call_Inputs_i8_ptr_Inputs_ref_const_1693_86a72(
                &raw mut gtest_ar,
                &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<
                    ElementsAreMatcher<__Cr_tuple_39ed7<*mut rt::c_void>>,
                >(ElementsAre_mutrtcvoid(&std::ptr::null_mut::<rt::c_void>())),
                c"dead0->inputs()".as_ptr(),
                &Node::inputs(dead0),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_3f99::internal_call_Uses_i8_ptr_Uses_ref_const_1693_7642c(
                &raw mut gtest_ar,
                &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<
                    ElementsAreMatcher<__Cr_tuple_39ed7<*mut Node>>,
                >(ElementsAre::<*mut Node>(live0)),
                c"graph()->start()->uses()".as_ptr(),
                &Node::uses(TFGraph::start(GraphTest::graph(this as *mut GraphTest))),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_3f99::internal_call_Uses_i8_ptr_Uses_ref_const_1693_7642c(
                &raw mut gtest_ar,
                &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<
                    ElementsAreMatcher<__Cr_tuple_39ed7<*mut Node>>,
                >(ElementsAre::<*mut Node>(TFGraph::end(GraphTest::graph(this as *mut GraphTest)))),
                c"live0->uses()".as_ptr(),
                &Node::uses(live0),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static GraphTrimmerTest_DeadAndLiveUsesOfStart_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GraphTrimmerTest_DeadAndLiveUsesOfStart_Test_test_info_() {
    *GraphTrimmerTest_DeadAndLiveUsesOfStart_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6c0a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GraphTrimmerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeadAndLiveUsesOfStart".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    64,
                );
                t_2.live()
            },
            GetTypeId_GraphTrimmerTest(),
            SuiteApiResolver::<GraphTrimmerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                64,
            ),
            SuiteApiResolver::<GraphTrimmerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                64,
            ),
            unique_ptr_6c0a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GraphTrimmerTest_DeadAndLiveUsesOfStart_Test>>(
                    TestFactoryImpl::<GraphTrimmerTest_DeadAndLiveUsesOfStart_Test>::internal_new_fe1c9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphTrimmerTest_DeadAndLiveUsesOfStart_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphTrimmerTest::dtor(this as *mut GraphTrimmerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmerTest_Roots_Test {
    pub base: GraphTrimmerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmerTest_Roots_Test_vtable {
    pub destroy: unsafe fn(*mut GraphTrimmerTest_Roots_Test),
    pub delete: unsafe fn(*mut GraphTrimmerTest_Roots_Test),
    pub SetUp: unsafe fn(*mut GraphTrimmerTest_Roots_Test),
    pub TearDown: unsafe fn(*mut GraphTrimmerTest_Roots_Test),
    pub TestBody: unsafe fn(*mut GraphTrimmerTest_Roots_Test),
    pub Setup: unsafe fn(*mut GraphTrimmerTest_Roots_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphTrimmerTest_Roots_Test_VTABLE: rt::Const<(rt::VTable<GraphTrimmerTest_Roots_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GraphTrimmerTest_Roots_Test_vtable {
            destroy: GraphTrimmerTest_Roots_Test::dtor,
            delete: |p0| unsafe {
                GraphTrimmerTest_Roots_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: GraphTrimmerTest_Roots_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl GraphTrimmerTest_Roots_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphTrimmerTest::ctor(this as *mut GraphTrimmerTest);
        *(this as *mut *const rt::Table) = &raw const GraphTrimmerTest_Roots_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let live0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            kLive0.p(),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let live1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphTest::graph(this as *mut GraphTest),
            kLive0.p(),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::SetEnd(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::End(GraphTest::common(this as *mut GraphTest), 1),
                live0,
            ),
        );
        GraphTrimmerTest::TrimGraph_Node_ptr(this as *mut GraphTrimmerTest, live1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<UnorderedElementsAreMatcher<tuple_Node_ptr_Node_ptr>>::internal_call_Uses_i8_ptr_Uses_ref_const_1693_90685(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<UnorderedElementsAreMatcher<tuple_Node_ptr_Node_ptr>>(UnorderedElementsAre_Node_ptr_Node_ptr(live0, live1)), c"graph()->start()->uses()".as_ptr(), &Node::uses(TFGraph::start(GraphTest::graph(this as *mut GraphTest))));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static GraphTrimmerTest_Roots_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GraphTrimmerTest_Roots_Test_test_info_() {
    *GraphTrimmerTest_Roots_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9030);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GraphTrimmerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Roots".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    75,
                );
                t_2.live()
            },
            GetTypeId_GraphTrimmerTest(),
            SuiteApiResolver::<GraphTrimmerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                75,
            ),
            SuiteApiResolver::<GraphTrimmerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                75,
            ),
            unique_ptr_9030::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GraphTrimmerTest_Roots_Test>>(TestFactoryImpl::<
                    GraphTrimmerTest_Roots_Test,
                >::internal_new_09dd4(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphTrimmerTest_Roots_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphTrimmerTest::dtor(this as *mut GraphTrimmerTest); }
}
