// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/checkpoint-elimination-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::compiler::checkpoint_elimination::CheckpointElimination;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::graph_reducer::{AdvancedReducer_Editor, Reduction};
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::base::flags::Flags_Property_u8;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{make_unique_5bcc, unique_ptr_9c12};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_CheckpointEliminationTest, SuiteApiResolver_CheckpointEliminationTest,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_nice_strict::StrictMock_MockAdvancedReducerEditor;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckpointEliminationTest {
    pub base: GraphTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckpointEliminationTest_vtable {
    pub destroy: unsafe fn(*mut CheckpointEliminationTest),
    pub delete: unsafe fn(*mut CheckpointEliminationTest),
    pub SetUp: unsafe fn(*mut CheckpointEliminationTest),
    pub TearDown: unsafe fn(*mut CheckpointEliminationTest),
    pub TestBody: unsafe fn(*mut CheckpointEliminationTest),
    pub Setup: unsafe fn(*mut CheckpointEliminationTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CheckpointEliminationTest_VTABLE: rt::Const<(rt::VTable<CheckpointEliminationTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CheckpointEliminationTest_vtable {
            destroy: CheckpointEliminationTest::dtor,
            delete: |p0| unsafe {
                CheckpointEliminationTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CheckpointEliminationTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphTest::ctor(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) = &raw const CheckpointEliminationTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphTest::dtor(this as *mut GraphTest); }

    #[inline]
    pub unsafe fn Reduce_Editor_ptr(
        this: *mut Self,
        editor: *mut AdvancedReducer_Editor,
        node: *mut Node,
    ) -> Reduction {
        let mut reducer = rt::room!(CheckpointElimination);
        CheckpointElimination::ctor(&raw mut reducer, editor);
        CheckpointElimination::Reduce(&raw mut reducer, node)
    }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        rt::large!(editor, StrictMock_MockAdvancedReducerEditor);
        StrictMock_MockAdvancedReducerEditor::ctor(editor);
        let _editor = rt::guard(editor);
        Self::Reduce_Editor_ptr(this, editor as *mut AdvancedReducer_Editor, node)
    }
}

pub static kOpNoWrite: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_kOpNoWrite() {
    Operator::ctor(
        kOpNoWrite.start(),
        0,
        Flags_Property_u8::new_Property(Operator::kNoWrite),
        c"OpNoWrite".as_ptr(),
        0,
        1,
        0,
        0,
        1,
        0,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckpointEliminationTest_CheckpointChain_Test {
    pub base: CheckpointEliminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckpointEliminationTest_CheckpointChain_Test_vtable {
    pub destroy: unsafe fn(*mut CheckpointEliminationTest_CheckpointChain_Test),
    pub delete: unsafe fn(*mut CheckpointEliminationTest_CheckpointChain_Test),
    pub SetUp: unsafe fn(*mut CheckpointEliminationTest_CheckpointChain_Test),
    pub TearDown: unsafe fn(*mut CheckpointEliminationTest_CheckpointChain_Test),
    pub TestBody: unsafe fn(*mut CheckpointEliminationTest_CheckpointChain_Test),
    pub Setup:
        unsafe fn(*mut CheckpointEliminationTest_CheckpointChain_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CheckpointEliminationTest_CheckpointChain_Test_VTABLE: rt::Const<(
    rt::VTable<CheckpointEliminationTest_CheckpointChain_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CheckpointEliminationTest_CheckpointChain_Test_vtable {
        destroy: CheckpointEliminationTest_CheckpointChain_Test::dtor,
        delete: |p0| unsafe {
            CheckpointEliminationTest_CheckpointChain_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CheckpointEliminationTest_CheckpointChain_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CheckpointEliminationTest_CheckpointChain_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CheckpointEliminationTest::ctor(this as *mut CheckpointEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const CheckpointEliminationTest_CheckpointChain_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let frame_state = GraphTest::EmptyFrameState(this as *mut GraphTest);
        let checkpoint1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Checkpoint(GraphTest::common(this as *mut GraphTest)),
            frame_state,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            control,
        );
        let effect_link =
            TFGraph::NewNode_Node_ptr(GraphTest::graph(this as *mut GraphTest), kOpNoWrite.p(), checkpoint1);
        let checkpoint2 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::Checkpoint(GraphTest::common(this as *mut GraphTest)),
            frame_state,
            effect_link,
            control,
        );
        let r = CheckpointEliminationTest::Reduce(this as *mut CheckpointEliminationTest, checkpoint2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.Changed()),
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
                        string_view {
                            __data_: c"../../test/unittests/compiler/checkpoint-elimination-unittest.cc".as_ptr(),
                            __size_: 64,
                        },
                        53,
                        string::to_string_view({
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
            EqHelper::Compare_Node_ptr_Node_ptr(
                &raw mut gtest_ar,
                c"effect_link".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const effect_link,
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
                        c"../../test/unittests/compiler/checkpoint-elimination-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static CheckpointEliminationTest_CheckpointChain_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CheckpointEliminationTest_CheckpointChain_Test_test_info_() {
    *CheckpointEliminationTest_CheckpointChain_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9c12);
        string::ctor_0(t_1.p(), c"CheckpointEliminationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckpointChain".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/checkpoint-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    44,
                );
                t_2.live()
            },
            GetTypeId_CheckpointEliminationTest(),
            SuiteApiResolver_CheckpointEliminationTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/checkpoint-elimination-unittest.cc".as_ptr(),
                44,
            ),
            SuiteApiResolver_CheckpointEliminationTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/checkpoint-elimination-unittest.cc".as_ptr(),
                44,
            ),
            unique_ptr_9c12::release({
                *t_4.p() = make_unique_5bcc();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CheckpointEliminationTest_CheckpointChain_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CheckpointEliminationTest::dtor(this as *mut CheckpointEliminationTest); }
}
