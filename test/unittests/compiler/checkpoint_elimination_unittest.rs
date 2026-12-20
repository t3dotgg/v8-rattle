// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/checkpoint-elimination-unittest.cc

use crate::lib::memory::{UniquePtrCheckpointEliminationTestCheckpointChainTest, allocator, make_unique};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::flags::Flags;
use crate::src::compiler::checkpoint_elimination::CheckpointElimination;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::graph_reducer::{AdvancedReducerEditor, Reduction};
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::test_::unittests::compiler::graph_reducer_unittest::MockAdvancedReducerEditor;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_checkpoint_elimination_test;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_nice_strict::StrictMock;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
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
pub struct CheckpointEliminationTest {
    pub base: GraphTest,
}

impl CheckpointEliminationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTest::construct(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) = &raw const CHECKPOINT_ELIMINATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphTest::destroy(this as *mut GraphTest); }

    #[inline]
    pub unsafe fn reduce_advanced_reducer_editor(
        this: *mut Self,
        editor: *mut AdvancedReducerEditor,
        node: *mut Node,
    ) -> Reduction {
        rt::local!(reducer = CheckpointElimination::construct(editor));
        CheckpointElimination::reduce(reducer, node)
    }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        Self::reduce_advanced_reducer_editor(this, editor as *mut AdvancedReducerEditor, node)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckpointEliminationTestVtable {
    pub destroy: unsafe fn(*mut CheckpointEliminationTest),
    pub delete: unsafe fn(*mut CheckpointEliminationTest),
    pub set_up: unsafe fn(*mut CheckpointEliminationTest),
    pub tear_down: unsafe fn(*mut CheckpointEliminationTest),
    pub test_body: unsafe fn(*mut CheckpointEliminationTest),
    pub setup: unsafe fn(*mut CheckpointEliminationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CHECKPOINT_ELIMINATION_TEST_VTABLE: rt::Const<(rt::VTable<CheckpointEliminationTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CheckpointEliminationTestVtable {
            destroy: CheckpointEliminationTest::destroy,
            delete: |p0| unsafe {
                CheckpointEliminationTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub static OP_NO_WRITE: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_op_no_write() {
    Operator::construct(
        OP_NO_WRITE.start(),
        0,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
        c"OpNoWrite".as_ptr(),
        0,
        1,
        0,
        0,
        1,
        0,
    );
}

// -----------------------------------------------------------------------------
// Checkpoint

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckpointEliminationTestCheckpointChainTest {
    pub base: CheckpointEliminationTest,
}

impl CheckpointEliminationTestCheckpointChainTest {
    pub unsafe fn test_body(this: *mut Self) {
        let control = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let frame_state = GraphTest::empty_frame_state(this as *mut GraphTest);
        let checkpoint1 = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::checkpoint(GraphTest::common(this as *mut GraphTest)),
            frame_state,
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            control,
        );
        let effect_link =
            TFGraph::new_node_operator_node(GraphTest::graph(this as *mut GraphTest), OP_NO_WRITE.p(), checkpoint1);
        let checkpoint2 = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::checkpoint(GraphTest::common(this as *mut GraphTest)),
            frame_state,
            effect_link,
            control,
        );
        let r = CheckpointEliminationTest::reduce(this as *mut CheckpointEliminationTest, checkpoint2);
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
                            __data: c"../../test/unittests/compiler/checkpoint-elimination-unittest.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        53,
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
                c"effect_link".as_ptr(),
                c"r.replacement()".as_ptr(),
                &raw const effect_link,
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
                        c"../../test/unittests/compiler/checkpoint-elimination-unittest.cc".as_ptr(),
                        54,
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
        rt::temp!(t_4, UniquePtrCheckpointEliminationTestCheckpointChainTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CheckpointEliminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckpointChain".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/checkpoint-elimination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    44,
                );
                t_2.live()
            },
            get_type_id_checkpoint_elimination_test(),
            SuiteApiResolver::<CheckpointEliminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/checkpoint-elimination-unittest.cc".as_ptr(),
                44,
            ),
            SuiteApiResolver::<CheckpointEliminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/checkpoint-elimination-unittest.cc".as_ptr(),
                44,
            ),
            UniquePtrCheckpointEliminationTestCheckpointChainTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CheckpointEliminationTestCheckpointChainTest>>(TestFactoryImplVtable::<CheckpointEliminationTestCheckpointChainTest>::new_checkpoint_elimination_test_checkpoint_chain_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CheckpointEliminationTestCheckpointChainTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CheckpointEliminationTest::construct(this as *mut CheckpointEliminationTest);
        *(this as *mut *const rt::Table) =
            &raw const CHECKPOINT_ELIMINATION_TEST_CHECKPOINT_CHAIN_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Checkpoint
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CheckpointEliminationTest::destroy(this as *mut CheckpointEliminationTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckpointEliminationTestCheckpointChainTestVtable {
    pub destroy: unsafe fn(*mut CheckpointEliminationTestCheckpointChainTest),
    pub delete: unsafe fn(*mut CheckpointEliminationTestCheckpointChainTest),
    pub set_up: unsafe fn(*mut CheckpointEliminationTestCheckpointChainTest),
    pub tear_down: unsafe fn(*mut CheckpointEliminationTestCheckpointChainTest),
    pub test_body: unsafe fn(*mut CheckpointEliminationTestCheckpointChainTest),
    pub setup: unsafe fn(*mut CheckpointEliminationTestCheckpointChainTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CHECKPOINT_ELIMINATION_TEST_CHECKPOINT_CHAIN_TEST_VTABLE: rt::Const<(
    rt::VTable<CheckpointEliminationTestCheckpointChainTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CheckpointEliminationTestCheckpointChainTestVtable {
        destroy: CheckpointEliminationTestCheckpointChainTest::destroy,
        delete: |p0| unsafe {
            CheckpointEliminationTestCheckpointChainTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CheckpointEliminationTestCheckpointChainTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
