// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/graph-trimmer-unittest.cc

use crate::lib::memory::{
    UniquePtrGraphTrimmerTestDeadAndLiveUsesOfStartTest, UniquePtrGraphTrimmerTestDeadUseOfStartTest,
    UniquePtrGraphTrimmerTestEmptyTest, UniquePtrGraphTrimmerTestRootsTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::lib::tuple::tuple;
use crate::src::base::flags::Flags;
use crate::src::base::macros::arraysize;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::graph_trimmer::GraphTrimmer;
use crate::src::compiler::node::{Node, NodeInputs, NodeUses};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    elements_are_mutrtcvoid, unordered_elements_are_node,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_graph_trimmer_test;
use crate::test_::unittests::test_utils::{WithInternalIsolateMixinTestWithContext, WithZoneMixin};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAreMatcher, PredicateFormatterFromMatcher, PredicateFormatterFromMatcherMutrtcvoid,
    PredicateFormatterFromMatcherNodePtrTupleElementsAreMatcher, UnorderedElementsAreMatcherNode, elements_are_3,
    make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmerTest {
    pub base: GraphTest,
}

impl GraphTrimmerTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphTest::destroy(this as *mut GraphTest); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTest::construct(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) = &raw const GRAPH_TRIMMER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn trim_graph_with_root(this: *mut Self, root: *mut Node) {
        let roots: [*mut Node; 1] = [root];
        rt::object!(
            trimmer = GraphTrimmer::construct(
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                ),
                GraphTest::graph(this as *mut GraphTest)
            )
        );
        GraphTrimmer::trim_graph_with_begin_2(
            trimmer,
            &raw const roots[0],
            (&raw const roots as *const *mut Node).add(arraysize!(roots)),
        );
    }

    #[inline]
    pub unsafe fn trim_graph(this: *mut Self) {
        rt::object!(
            trimmer = GraphTrimmer::construct(
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                ),
                GraphTest::graph(this as *mut GraphTest)
            )
        );
        GraphTrimmer::trim_graph(trimmer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmerTestVtable {
    pub destroy: unsafe fn(*mut GraphTrimmerTest),
    pub delete: unsafe fn(*mut GraphTrimmerTest),
    pub set_up: unsafe fn(*mut GraphTrimmerTest),
    pub tear_down: unsafe fn(*mut GraphTrimmerTest),
    pub test_body: unsafe fn(*mut GraphTrimmerTest),
    pub setup: unsafe fn(*mut GraphTrimmerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_TRIMMER_TEST_VTABLE: rt::Const<(rt::VTable<GraphTrimmerTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphTrimmerTestVtable {
        destroy: GraphTrimmerTest::destroy,
        delete: |p0| unsafe {
            GraphTrimmerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static DEAD0: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_dead0() {
    Operator::construct(
        DEAD0.start(),
        IrOpcodeValue::Dead as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"Dead0".as_ptr(),
        0,
        0,
        1,
        0,
        0,
        0,
    );
}

pub static LIVE0: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_live0() {
    Operator::construct(
        LIVE0.start(),
        IrOpcodeValue::Dead as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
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
pub struct GraphTrimmerTestEmptyTest {
    pub base: GraphTrimmerTest,
}

impl GraphTrimmerTestEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::start(GraphTest::common(this as *mut GraphTest), 0),
        );
        let end = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::end(GraphTest::common(this as *mut GraphTest), 1),
            start,
        );
        TFGraph::set_start(GraphTest::graph(this as *mut GraphTest), start);
        TFGraph::set_end(GraphTest::graph(this as *mut GraphTest), end);
        GraphTrimmerTest::trim_graph(this as *mut GraphTrimmerTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"end".as_ptr(),
                c"graph()->end()".as_ptr(),
                &raw const end,
                &TFGraph::end(GraphTest::graph(this as *mut GraphTest)),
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
                        c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"graph()->start()".as_ptr(),
                &raw const start,
                &TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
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
                        c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"end->InputAt(0)".as_ptr(),
                &raw const start,
                &Node::input_at(end, 0),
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
                        c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                        51,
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
    *TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrGraphTrimmerTestEmptyTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"GraphTrimmerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Empty".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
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
                get_type_id_graph_trimmer_test(),
                SuiteApiResolver::<GraphTrimmerTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                    43,
                ),
                SuiteApiResolver::<GraphTrimmerTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                    43,
                ),
                UniquePtrGraphTrimmerTestEmptyTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<GraphTrimmerTestEmptyTest>>(
                        TestFactoryImplVtable::<GraphTrimmerTestEmptyTest>::new_graph_trimmer_test_empty_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl GraphTrimmerTestEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTrimmerTest::construct(this as *mut GraphTrimmerTest);
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_TRIMMER_TEST_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphTrimmerTest::destroy(this as *mut GraphTrimmerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmerTestEmptyTestVtable {
    pub destroy: unsafe fn(*mut GraphTrimmerTestEmptyTest),
    pub delete: unsafe fn(*mut GraphTrimmerTestEmptyTest),
    pub set_up: unsafe fn(*mut GraphTrimmerTestEmptyTest),
    pub tear_down: unsafe fn(*mut GraphTrimmerTestEmptyTest),
    pub test_body: unsafe fn(*mut GraphTrimmerTestEmptyTest),
    pub setup: unsafe fn(*mut GraphTrimmerTestEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_TRIMMER_TEST_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<GraphTrimmerTestEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GraphTrimmerTestEmptyTestVtable {
            destroy: GraphTrimmerTestEmptyTest::destroy,
            delete: |p0| unsafe {
                GraphTrimmerTestEmptyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: GraphTrimmerTestEmptyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmerTestDeadUseOfStartTest {
    pub base: GraphTrimmerTest,
}

impl GraphTrimmerTestDeadUseOfStartTest {
    pub unsafe fn test_body(this: *mut Self) {
        let dead0 = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            DEAD0.p(),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::set_end(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::end(GraphTest::common(this as *mut GraphTest), 1),
                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
            ),
        );
        GraphTrimmerTest::trim_graph(this as *mut GraphTrimmerTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherMutrtcvoid::call::<
                NodeInputs,
                ElementsAreMatcher<tuple<*mut rt::c_void>>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<*mut rt::c_void>>>(
                    elements_are_mutrtcvoid(&std::ptr::null_mut::<rt::c_void>()),
                ),
                c"dead0->inputs()".as_ptr(),
                &Node::inputs(dead0),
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
                        c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherNodePtrTupleElementsAreMatcher::call::<
                NodeUses,
                ElementsAreMatcher<tuple<*mut Node>>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<*mut Node>>>(elements_are_3::<
                    *mut Node,
                >(
                    TFGraph::end(GraphTest::graph(this as *mut GraphTest)),
                )),
                c"graph()->start()->uses()".as_ptr(),
                &Node::uses(TFGraph::start(GraphTest::graph(this as *mut GraphTest))),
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
                        c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GRAPH_TRIMMER_TEST_DEAD_USE_OF_START_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_graph_trimmer_test_dead_use_of_start_test_test_info() {
    *GRAPH_TRIMMER_TEST_DEAD_USE_OF_START_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGraphTrimmerTestDeadUseOfStartTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GraphTrimmerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeadUseOfStart".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_graph_trimmer_test(),
            SuiteApiResolver::<GraphTrimmerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolver::<GraphTrimmerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                55,
            ),
            UniquePtrGraphTrimmerTestDeadUseOfStartTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GraphTrimmerTestDeadUseOfStartTest>>(TestFactoryImplVtable::<GraphTrimmerTestDeadUseOfStartTest>::new_graph_trimmer_test_dead_use_of_start_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphTrimmerTestDeadUseOfStartTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTrimmerTest::construct(this as *mut GraphTrimmerTest);
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_TRIMMER_TEST_DEAD_USE_OF_START_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphTrimmerTest::destroy(this as *mut GraphTrimmerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmerTestDeadUseOfStartTestVtable {
    pub destroy: unsafe fn(*mut GraphTrimmerTestDeadUseOfStartTest),
    pub delete: unsafe fn(*mut GraphTrimmerTestDeadUseOfStartTest),
    pub set_up: unsafe fn(*mut GraphTrimmerTestDeadUseOfStartTest),
    pub tear_down: unsafe fn(*mut GraphTrimmerTestDeadUseOfStartTest),
    pub test_body: unsafe fn(*mut GraphTrimmerTestDeadUseOfStartTest),
    pub setup: unsafe fn(*mut GraphTrimmerTestDeadUseOfStartTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_TRIMMER_TEST_DEAD_USE_OF_START_TEST_VTABLE: rt::Const<(
    rt::VTable<GraphTrimmerTestDeadUseOfStartTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphTrimmerTestDeadUseOfStartTestVtable {
        destroy: GraphTrimmerTestDeadUseOfStartTest::destroy,
        delete: |p0| unsafe {
            GraphTrimmerTestDeadUseOfStartTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GraphTrimmerTestDeadUseOfStartTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmerTestDeadAndLiveUsesOfStartTest {
    pub base: GraphTrimmerTest,
}

impl GraphTrimmerTestDeadAndLiveUsesOfStartTest {
    pub unsafe fn test_body(this: *mut Self) {
        let dead0 = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            DEAD0.p(),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let live0 = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            LIVE0.p(),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::set_end(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::end(GraphTest::common(this as *mut GraphTest), 1),
                live0,
            ),
        );
        GraphTrimmerTest::trim_graph(this as *mut GraphTrimmerTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherMutrtcvoid::call::<
                NodeInputs,
                ElementsAreMatcher<tuple<*mut rt::c_void>>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<*mut rt::c_void>>>(
                    elements_are_mutrtcvoid(&std::ptr::null_mut::<rt::c_void>()),
                ),
                c"dead0->inputs()".as_ptr(),
                &Node::inputs(dead0),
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
                        c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherNodePtrTupleElementsAreMatcher::call::<
                NodeUses,
                ElementsAreMatcher<tuple<*mut Node>>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<*mut Node>>>(elements_are_3::<
                    *mut Node,
                >(
                    live0
                )),
                c"graph()->start()->uses()".as_ptr(),
                &Node::uses(TFGraph::start(GraphTest::graph(this as *mut GraphTest))),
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
                        c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherNodePtrTupleElementsAreMatcher::call::<
                NodeUses,
                ElementsAreMatcher<tuple<*mut Node>>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<*mut Node>>>(elements_are_3::<
                    *mut Node,
                >(
                    TFGraph::end(GraphTest::graph(this as *mut GraphTest)),
                )),
                c"live0->uses()".as_ptr(),
                &Node::uses(live0),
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
                        c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GRAPH_TRIMMER_TEST_DEAD_AND_LIVE_USES_OF_START_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_graph_trimmer_test_dead_and_live_uses_of_start_test_test_info() {
    *GRAPH_TRIMMER_TEST_DEAD_AND_LIVE_USES_OF_START_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGraphTrimmerTestDeadAndLiveUsesOfStartTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GraphTrimmerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeadAndLiveUsesOfStart".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_graph_trimmer_test(),
            SuiteApiResolver::<GraphTrimmerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                64,
            ),
            SuiteApiResolver::<GraphTrimmerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                64,
            ),
            UniquePtrGraphTrimmerTestDeadAndLiveUsesOfStartTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GraphTrimmerTestDeadAndLiveUsesOfStartTest>>(TestFactoryImplVtable::<GraphTrimmerTestDeadAndLiveUsesOfStartTest>::new_graph_trimmer_test_dead_and_live_uses_of_start_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphTrimmerTestDeadAndLiveUsesOfStartTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTrimmerTest::construct(this as *mut GraphTrimmerTest);
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_TRIMMER_TEST_DEAD_AND_LIVE_USES_OF_START_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphTrimmerTest::destroy(this as *mut GraphTrimmerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmerTestDeadAndLiveUsesOfStartTestVtable {
    pub destroy: unsafe fn(*mut GraphTrimmerTestDeadAndLiveUsesOfStartTest),
    pub delete: unsafe fn(*mut GraphTrimmerTestDeadAndLiveUsesOfStartTest),
    pub set_up: unsafe fn(*mut GraphTrimmerTestDeadAndLiveUsesOfStartTest),
    pub tear_down: unsafe fn(*mut GraphTrimmerTestDeadAndLiveUsesOfStartTest),
    pub test_body: unsafe fn(*mut GraphTrimmerTestDeadAndLiveUsesOfStartTest),
    pub setup: unsafe fn(*mut GraphTrimmerTestDeadAndLiveUsesOfStartTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_TRIMMER_TEST_DEAD_AND_LIVE_USES_OF_START_TEST_VTABLE: rt::Const<(
    rt::VTable<GraphTrimmerTestDeadAndLiveUsesOfStartTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphTrimmerTestDeadAndLiveUsesOfStartTestVtable {
        destroy: GraphTrimmerTestDeadAndLiveUsesOfStartTest::destroy,
        delete: |p0| unsafe {
            GraphTrimmerTestDeadAndLiveUsesOfStartTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GraphTrimmerTestDeadAndLiveUsesOfStartTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmerTestRootsTest {
    pub base: GraphTrimmerTest,
}

impl GraphTrimmerTestRootsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let live0 = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            LIVE0.p(),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        let live1 = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            LIVE0.p(),
            TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
        );
        TFGraph::set_end(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::end(GraphTest::common(this as *mut GraphTest), 1),
                live0,
            ),
        );
        GraphTrimmerTest::trim_graph_with_root(this as *mut GraphTrimmerTest, live1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<UnorderedElementsAreMatcherNode>::call::<
                NodeUses,
                UnorderedElementsAreMatcherNode,
                2,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<UnorderedElementsAreMatcherNode>(
                    unordered_elements_are_node(live0, live1),
                ),
                c"graph()->start()->uses()".as_ptr(),
                &Node::uses(TFGraph::start(GraphTest::graph(this as *mut GraphTest))),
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
                        c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GRAPH_TRIMMER_TEST_ROOTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_graph_trimmer_test_roots_test_test_info() {
    *GRAPH_TRIMMER_TEST_ROOTS_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrGraphTrimmerTestRootsTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"GraphTrimmerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Roots".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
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
                get_type_id_graph_trimmer_test(),
                SuiteApiResolver::<GraphTrimmerTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                    75,
                ),
                SuiteApiResolver::<GraphTrimmerTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/compiler/graph-trimmer-unittest.cc".as_ptr(),
                    75,
                ),
                UniquePtrGraphTrimmerTestRootsTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<GraphTrimmerTestRootsTest>>(
                        TestFactoryImplVtable::<GraphTrimmerTestRootsTest>::new_graph_trimmer_test_roots_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl GraphTrimmerTestRootsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTrimmerTest::construct(this as *mut GraphTrimmerTest);
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_TRIMMER_TEST_ROOTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphTrimmerTest::destroy(this as *mut GraphTrimmerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmerTestRootsTestVtable {
    pub destroy: unsafe fn(*mut GraphTrimmerTestRootsTest),
    pub delete: unsafe fn(*mut GraphTrimmerTestRootsTest),
    pub set_up: unsafe fn(*mut GraphTrimmerTestRootsTest),
    pub tear_down: unsafe fn(*mut GraphTrimmerTestRootsTest),
    pub test_body: unsafe fn(*mut GraphTrimmerTestRootsTest),
    pub setup: unsafe fn(*mut GraphTrimmerTestRootsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_TRIMMER_TEST_ROOTS_TEST_VTABLE: rt::Const<(rt::VTable<GraphTrimmerTestRootsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GraphTrimmerTestRootsTestVtable {
            destroy: GraphTrimmerTestRootsTest::destroy,
            delete: |p0| unsafe {
                GraphTrimmerTestRootsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: GraphTrimmerTestRootsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
