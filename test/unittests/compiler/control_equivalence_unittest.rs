// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/control-equivalence-unittest.cc

use crate::lib::memory::{
    UniquePtrControlEquivalenceTestDiamond1Test, UniquePtrControlEquivalenceTestDiamond2Test,
    UniquePtrControlEquivalenceTestDiamond3Test, UniquePtrControlEquivalenceTestEmpty1Test,
    UniquePtrControlEquivalenceTestEmpty2Test, UniquePtrControlEquivalenceTestIrreducibleTest,
    UniquePtrControlEquivalenceTestLoop1Test, UniquePtrControlEquivalenceTestLoop2Test,
    UniquePtrControlEquivalenceTestSwitch1Test, allocator, make_unique,
};
use crate::lib::ostream::shl_3;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::control_equivalence::ControlEquivalence;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_graph_visualizer::{GraphAsJSON, as_json_tf_graph};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone_containers::{NodeVector, ZoneVector};
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_control_equivalence_test;
use crate::test_::unittests::test_utils::TestWithNativeContextAndZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTest {
    pub base: GraphTest,
    pub all_nodes: NodeVector,
    pub classes: ZoneVector<usize>,
}

impl ControlEquivalenceTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphTest::destroy(this as *mut GraphTest); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTest::construct(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) = rt::table!(CONTROL_EQUIVALENCE_TEST_VTABLE);
        (*this).all_nodes =
            NodeVector::new(TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        (*this).classes =
            ZoneVector::<usize>::new(TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        Self::store(this, TFGraph::start(GraphTest::graph(this as *mut GraphTest)));
    }

    #[inline]
    pub unsafe fn compute_equivalence(this: *mut Self, end_node: *mut Node) {
        TFGraph::set_end(
            GraphTest::graph(this as *mut GraphTest),
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::end(GraphTest::common(this as *mut GraphTest), 1),
                end_node,
            ),
        );
        if V8_FLAGS.trace_turbo.to_bool() {
            rt::local!(table = SourcePositionTable::construct(GraphTest::graph(this as *mut GraphTest)));
            rt::local!(table2 = NodeOriginTable::construct(GraphTest::graph(this as *mut GraphTest)));
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl_3::<StdoutStream, *const GraphAsJSON>(
                    t.live(),
                    &as_json_tf_graph(GraphTest::graph(this as *mut GraphTest), table, table2),
                );
            }
        }
        let mut equivalence = ControlEquivalence::new(
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            GraphTest::graph(this as *mut GraphTest),
        );
        ControlEquivalence::run(&raw mut equivalence, end_node);
        ZoneVector::<usize>::resize(
            &raw mut (*this).classes,
            TFGraph::node_count(GraphTest::graph(this as *mut GraphTest)),
        );
        for node in rt::values(
            NodeVector::begin_mut(&raw mut (*this).all_nodes),
            NodeVector::end_mut(&raw mut (*this).all_nodes),
        ) {
            *ZoneVector::<usize>::index_mut(&raw mut (*this).classes, Node::id(node) as usize) =
                ControlEquivalence::class_of(&raw mut equivalence, node);
        }
    }

    #[inline]
    pub unsafe fn is_equivalence_class(this: *mut Self, length: usize, nodes: *mut *mut Node) -> bool {
        rt::local!(
            in_class = BitVector::construct_with_length(
                TFGraph::node_count(GraphTest::graph(this as *mut GraphTest)) as i32,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
            )
        );
        let expected_class =
            *ZoneVector::<usize>::index_mut(&raw mut (*this).classes, Node::id(*nodes.add(0)) as usize);
        for i in 0..length {
            BitVector::add(in_class, Node::id(*nodes.add(i)) as i32);
        }
        for node in rt::values(
            NodeVector::begin_mut(&raw mut (*this).all_nodes),
            NodeVector::end_mut(&raw mut (*this).all_nodes),
        ) {
            if BitVector::contains(in_class, Node::id(node) as i32) {
                if *ZoneVector::<usize>::index_mut(&raw mut (*this).classes, Node::id(node) as usize) != expected_class
                {
                    return false;
                }
            } else if *ZoneVector::<usize>::index_mut(&raw mut (*this).classes, Node::id(node) as usize)
                == expected_class
            {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut Node { GraphTest::number_constant(this as *mut GraphTest, 0.0) }

    #[inline]
    pub unsafe fn branch(this: *mut Self, control: *mut Node) -> *mut Node {
        Self::store(
            this,
            TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::branch(
                    GraphTest::common(this as *mut GraphTest),
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                Self::value(this),
                control,
            ),
        )
    }

    #[inline]
    pub unsafe fn if_true(this: *mut Self, control: *mut Node) -> *mut Node {
        Self::store(
            this,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
                control,
            ),
        )
    }

    #[inline]
    pub unsafe fn if_false(this: *mut Self, control: *mut Node) -> *mut Node {
        Self::store(
            this,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
                control,
            ),
        )
    }

    #[inline]
    pub unsafe fn merge1(this: *mut Self, control: *mut Node) -> *mut Node {
        Self::store(
            this,
            TFGraph::new_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 1),
                control,
            ),
        )
    }

    #[inline]
    pub unsafe fn merge2(this: *mut Self, control1: *mut Node, control2: *mut Node) -> *mut Node {
        Self::store(
            this,
            TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
                control1,
                control2,
            ),
        )
    }

    #[inline]
    pub unsafe fn loop2(this: *mut Self, control: *mut Node) -> *mut Node {
        Self::store(
            this,
            TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::loop_(GraphTest::common(this as *mut GraphTest), 2, &FeedbackSource::new()),
                control,
                control,
            ),
        )
    }

    #[inline]
    pub unsafe fn store(this: *mut Self, node: *mut Node) -> *mut Node {
        NodeVector::push_back_copy(&raw mut (*this).all_nodes, &raw const node);
        node
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestVtable {
    pub destroy: unsafe fn(*mut ControlEquivalenceTest),
    pub delete: unsafe fn(*mut ControlEquivalenceTest),
    pub set_up: unsafe fn(*mut ControlEquivalenceTest),
    pub tear_down: unsafe fn(*mut ControlEquivalenceTest),
    pub test_body: unsafe fn(*mut ControlEquivalenceTest),
    pub setup: unsafe fn(*mut ControlEquivalenceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONTROL_EQUIVALENCE_TEST_VTABLE: rt::Const<(rt::VTable<ControlEquivalenceTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ControlEquivalenceTestVtable {
            destroy: ControlEquivalenceTest::destroy,
            delete: |p0| unsafe {
                ControlEquivalenceTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

// -----------------------------------------------------------------------------
// Test cases.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestEmpty1Test {
    pub base: ControlEquivalenceTest,
}

impl ControlEquivalenceTestEmpty1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        ControlEquivalenceTest::compute_equivalence(this as *mut ControlEquivalenceTest, start);
        let mut n: [*mut Node; 1] = [start];
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n),
                        &raw mut n as *mut *mut Node
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                        111,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Empty1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                107,
            ))
            .0,
            get_type_id_control_equivalence_test(),
            SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                107,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                107,
            ),
            UniquePtrControlEquivalenceTestEmpty1Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ControlEquivalenceTestEmpty1Test>,
                    UniquePtrControlEquivalenceTestEmpty1Test,
                >(
                    TestFactoryImpl::<ControlEquivalenceTestEmpty1Test>::new_control_equivalence_test_empty1_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ControlEquivalenceTestEmpty1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlEquivalenceTest::construct(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) = rt::table!(CONTROL_EQUIVALENCE_TEST_EMPTY1_TEST_VTABLE);
        // -----------------------------------------------------------------------------
        // Test cases.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ControlEquivalenceTest::destroy(this as *mut ControlEquivalenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestEmpty1TestVtable {
    pub destroy: unsafe fn(*mut ControlEquivalenceTestEmpty1Test),
    pub delete: unsafe fn(*mut ControlEquivalenceTestEmpty1Test),
    pub set_up: unsafe fn(*mut ControlEquivalenceTestEmpty1Test),
    pub tear_down: unsafe fn(*mut ControlEquivalenceTestEmpty1Test),
    pub test_body: unsafe fn(*mut ControlEquivalenceTestEmpty1Test),
    pub setup: unsafe fn(*mut ControlEquivalenceTestEmpty1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONTROL_EQUIVALENCE_TEST_EMPTY1_TEST_VTABLE: rt::Const<(
    rt::VTable<ControlEquivalenceTestEmpty1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ControlEquivalenceTestEmpty1TestVtable {
        destroy: ControlEquivalenceTestEmpty1Test::destroy,
        delete: |p0| unsafe {
            ControlEquivalenceTestEmpty1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ControlEquivalenceTestEmpty1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestEmpty2Test {
    pub base: ControlEquivalenceTest,
}

impl ControlEquivalenceTestEmpty2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let merge1 = ControlEquivalenceTest::merge1(this as *mut ControlEquivalenceTest, start);
        ControlEquivalenceTest::compute_equivalence(this as *mut ControlEquivalenceTest, merge1);
        let mut n: [*mut Node; 2] = [start, merge1];
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n),
                        &raw mut n as *mut *mut Node
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                        120,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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

pub static CONTROL_EQUIVALENCE_TEST_EMPTY2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_control_equivalence_test_empty2_test_test_info() {
    *CONTROL_EQUIVALENCE_TEST_EMPTY2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Empty2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                115,
            ))
            .0,
            get_type_id_control_equivalence_test(),
            SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                115,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                115,
            ),
            UniquePtrControlEquivalenceTestEmpty2Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ControlEquivalenceTestEmpty2Test>,
                    UniquePtrControlEquivalenceTestEmpty2Test,
                >(
                    TestFactoryImpl::<ControlEquivalenceTestEmpty2Test>::new_control_equivalence_test_empty2_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ControlEquivalenceTestEmpty2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlEquivalenceTest::construct(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) = rt::table!(CONTROL_EQUIVALENCE_TEST_EMPTY2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ControlEquivalenceTest::destroy(this as *mut ControlEquivalenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestEmpty2TestVtable {
    pub destroy: unsafe fn(*mut ControlEquivalenceTestEmpty2Test),
    pub delete: unsafe fn(*mut ControlEquivalenceTestEmpty2Test),
    pub set_up: unsafe fn(*mut ControlEquivalenceTestEmpty2Test),
    pub tear_down: unsafe fn(*mut ControlEquivalenceTestEmpty2Test),
    pub test_body: unsafe fn(*mut ControlEquivalenceTestEmpty2Test),
    pub setup: unsafe fn(*mut ControlEquivalenceTestEmpty2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONTROL_EQUIVALENCE_TEST_EMPTY2_TEST_VTABLE: rt::Const<(
    rt::VTable<ControlEquivalenceTestEmpty2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ControlEquivalenceTestEmpty2TestVtable {
        destroy: ControlEquivalenceTestEmpty2Test::destroy,
        delete: |p0| unsafe {
            ControlEquivalenceTestEmpty2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ControlEquivalenceTestEmpty2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestDiamond1Test {
    pub base: ControlEquivalenceTest,
}

impl ControlEquivalenceTestDiamond1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let b = ControlEquivalenceTest::branch(this as *mut ControlEquivalenceTest, start);
        let t = ControlEquivalenceTest::if_true(this as *mut ControlEquivalenceTest, b);
        let f = ControlEquivalenceTest::if_false(this as *mut ControlEquivalenceTest, b);
        let m = ControlEquivalenceTest::merge2(this as *mut ControlEquivalenceTest, t, f);
        ControlEquivalenceTest::compute_equivalence(this as *mut ControlEquivalenceTest, m);
        {
            let mut n: [*mut Node; 3] = [b, m, start];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_2, Message);
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t_2.p());
                        let a = t_2.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            132,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
        }
        {
            let mut n: [*mut Node; 1] = [f];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_2, Message);
                        rt::temp!(t_3, string);
                        rt::temp!(t_4, AssertHelper);
                        Message::construct(t_2.p());
                        let a = t_2.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_4.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            133,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_3.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_3.live()
                            }),
                        );
                        AssertHelper::assign(t_4.live(), a);
                    }
                    return;
                }
            }
        }
        let mut n: [*mut Node; 1] = [t];
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n),
                        &raw mut n as *mut *mut Node
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                        134,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
                return;
            }
        }
    }
}

pub static CONTROL_EQUIVALENCE_TEST_DIAMOND1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_control_equivalence_test_diamond1_test_test_info() {
    *CONTROL_EQUIVALENCE_TEST_DIAMOND1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Diamond1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                124,
            ))
            .0,
            get_type_id_control_equivalence_test(),
            SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                124,
            ),
            UniquePtrControlEquivalenceTestDiamond1Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ControlEquivalenceTestDiamond1Test>,
                    UniquePtrControlEquivalenceTestDiamond1Test,
                >(
                    TestFactoryImpl::<ControlEquivalenceTestDiamond1Test>::new_control_equivalence_test_diamond1_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ControlEquivalenceTestDiamond1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlEquivalenceTest::construct(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) = rt::table!(CONTROL_EQUIVALENCE_TEST_DIAMOND1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ControlEquivalenceTest::destroy(this as *mut ControlEquivalenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestDiamond1TestVtable {
    pub destroy: unsafe fn(*mut ControlEquivalenceTestDiamond1Test),
    pub delete: unsafe fn(*mut ControlEquivalenceTestDiamond1Test),
    pub set_up: unsafe fn(*mut ControlEquivalenceTestDiamond1Test),
    pub tear_down: unsafe fn(*mut ControlEquivalenceTestDiamond1Test),
    pub test_body: unsafe fn(*mut ControlEquivalenceTestDiamond1Test),
    pub setup: unsafe fn(*mut ControlEquivalenceTestDiamond1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONTROL_EQUIVALENCE_TEST_DIAMOND1_TEST_VTABLE: rt::Const<(
    rt::VTable<ControlEquivalenceTestDiamond1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ControlEquivalenceTestDiamond1TestVtable {
        destroy: ControlEquivalenceTestDiamond1Test::destroy,
        delete: |p0| unsafe {
            ControlEquivalenceTestDiamond1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ControlEquivalenceTestDiamond1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestDiamond2Test {
    pub base: ControlEquivalenceTest,
}

impl ControlEquivalenceTestDiamond2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let b1 = ControlEquivalenceTest::branch(this as *mut ControlEquivalenceTest, start);
        let t1 = ControlEquivalenceTest::if_true(this as *mut ControlEquivalenceTest, b1);
        let f1 = ControlEquivalenceTest::if_false(this as *mut ControlEquivalenceTest, b1);
        let b2 = ControlEquivalenceTest::branch(this as *mut ControlEquivalenceTest, f1);
        let t2 = ControlEquivalenceTest::if_true(this as *mut ControlEquivalenceTest, b2);
        let f2 = ControlEquivalenceTest::if_false(this as *mut ControlEquivalenceTest, b2);
        let m2 = ControlEquivalenceTest::merge2(this as *mut ControlEquivalenceTest, t2, f2);
        let m1 = ControlEquivalenceTest::merge2(this as *mut ControlEquivalenceTest, t1, m2);
        ControlEquivalenceTest::compute_equivalence(this as *mut ControlEquivalenceTest, m1);
        {
            let mut n: [*mut Node; 3] = [b1, m1, start];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            150,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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
        {
            let mut n: [*mut Node; 1] = [t1];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            151,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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
        {
            let mut n: [*mut Node; 3] = [f1, b2, m2];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            152,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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
        {
            let mut n: [*mut Node; 1] = [t2];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            153,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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
        let mut n: [*mut Node; 1] = [f2];
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n),
                        &raw mut n as *mut *mut Node
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                        154,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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

pub static CONTROL_EQUIVALENCE_TEST_DIAMOND2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_control_equivalence_test_diamond2_test_test_info() {
    *CONTROL_EQUIVALENCE_TEST_DIAMOND2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Diamond2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                138,
            ))
            .0,
            get_type_id_control_equivalence_test(),
            SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                138,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                138,
            ),
            UniquePtrControlEquivalenceTestDiamond2Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ControlEquivalenceTestDiamond2Test>,
                    UniquePtrControlEquivalenceTestDiamond2Test,
                >(
                    TestFactoryImpl::<ControlEquivalenceTestDiamond2Test>::new_control_equivalence_test_diamond2_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ControlEquivalenceTestDiamond2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlEquivalenceTest::construct(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) = rt::table!(CONTROL_EQUIVALENCE_TEST_DIAMOND2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ControlEquivalenceTest::destroy(this as *mut ControlEquivalenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestDiamond2TestVtable {
    pub destroy: unsafe fn(*mut ControlEquivalenceTestDiamond2Test),
    pub delete: unsafe fn(*mut ControlEquivalenceTestDiamond2Test),
    pub set_up: unsafe fn(*mut ControlEquivalenceTestDiamond2Test),
    pub tear_down: unsafe fn(*mut ControlEquivalenceTestDiamond2Test),
    pub test_body: unsafe fn(*mut ControlEquivalenceTestDiamond2Test),
    pub setup: unsafe fn(*mut ControlEquivalenceTestDiamond2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONTROL_EQUIVALENCE_TEST_DIAMOND2_TEST_VTABLE: rt::Const<(
    rt::VTable<ControlEquivalenceTestDiamond2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ControlEquivalenceTestDiamond2TestVtable {
        destroy: ControlEquivalenceTestDiamond2Test::destroy,
        delete: |p0| unsafe {
            ControlEquivalenceTestDiamond2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ControlEquivalenceTestDiamond2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestDiamond3Test {
    pub base: ControlEquivalenceTest,
}

impl ControlEquivalenceTestDiamond3Test {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let b1 = ControlEquivalenceTest::branch(this as *mut ControlEquivalenceTest, start);
        let t1 = ControlEquivalenceTest::if_true(this as *mut ControlEquivalenceTest, b1);
        let f1 = ControlEquivalenceTest::if_false(this as *mut ControlEquivalenceTest, b1);
        let m1 = ControlEquivalenceTest::merge2(this as *mut ControlEquivalenceTest, t1, f1);
        let b2 = ControlEquivalenceTest::branch(this as *mut ControlEquivalenceTest, m1);
        let t2 = ControlEquivalenceTest::if_true(this as *mut ControlEquivalenceTest, b2);
        let f2 = ControlEquivalenceTest::if_false(this as *mut ControlEquivalenceTest, b2);
        let m2 = ControlEquivalenceTest::merge2(this as *mut ControlEquivalenceTest, t2, f2);
        ControlEquivalenceTest::compute_equivalence(this as *mut ControlEquivalenceTest, m2);
        {
            let mut n: [*mut Node; 5] = [b1, m1, b2, m2, start];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            170,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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
        {
            let mut n: [*mut Node; 1] = [t1];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            171,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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
        {
            let mut n: [*mut Node; 1] = [f1];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            172,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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
        {
            let mut n: [*mut Node; 1] = [t2];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            173,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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
        let mut n: [*mut Node; 1] = [f2];
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n),
                        &raw mut n as *mut *mut Node
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                        174,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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

pub static CONTROL_EQUIVALENCE_TEST_DIAMOND3_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_control_equivalence_test_diamond3_test_test_info() {
    *CONTROL_EQUIVALENCE_TEST_DIAMOND3_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Diamond3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                158,
            ))
            .0,
            get_type_id_control_equivalence_test(),
            SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                158,
            ),
            UniquePtrControlEquivalenceTestDiamond3Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ControlEquivalenceTestDiamond3Test>,
                    UniquePtrControlEquivalenceTestDiamond3Test,
                >(
                    TestFactoryImpl::<ControlEquivalenceTestDiamond3Test>::new_control_equivalence_test_diamond3_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ControlEquivalenceTestDiamond3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlEquivalenceTest::construct(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) = rt::table!(CONTROL_EQUIVALENCE_TEST_DIAMOND3_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ControlEquivalenceTest::destroy(this as *mut ControlEquivalenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestDiamond3TestVtable {
    pub destroy: unsafe fn(*mut ControlEquivalenceTestDiamond3Test),
    pub delete: unsafe fn(*mut ControlEquivalenceTestDiamond3Test),
    pub set_up: unsafe fn(*mut ControlEquivalenceTestDiamond3Test),
    pub tear_down: unsafe fn(*mut ControlEquivalenceTestDiamond3Test),
    pub test_body: unsafe fn(*mut ControlEquivalenceTestDiamond3Test),
    pub setup: unsafe fn(*mut ControlEquivalenceTestDiamond3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONTROL_EQUIVALENCE_TEST_DIAMOND3_TEST_VTABLE: rt::Const<(
    rt::VTable<ControlEquivalenceTestDiamond3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ControlEquivalenceTestDiamond3TestVtable {
        destroy: ControlEquivalenceTestDiamond3Test::destroy,
        delete: |p0| unsafe {
            ControlEquivalenceTestDiamond3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ControlEquivalenceTestDiamond3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestSwitch1Test {
    pub base: ControlEquivalenceTest,
}

impl ControlEquivalenceTestSwitch1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let b1 = ControlEquivalenceTest::branch(this as *mut ControlEquivalenceTest, start);
        let t1 = ControlEquivalenceTest::if_true(this as *mut ControlEquivalenceTest, b1);
        let f1 = ControlEquivalenceTest::if_false(this as *mut ControlEquivalenceTest, b1);
        let b2 = ControlEquivalenceTest::branch(this as *mut ControlEquivalenceTest, f1);
        let t2 = ControlEquivalenceTest::if_true(this as *mut ControlEquivalenceTest, b2);
        let f2 = ControlEquivalenceTest::if_false(this as *mut ControlEquivalenceTest, b2);
        let b3 = ControlEquivalenceTest::branch(this as *mut ControlEquivalenceTest, f2);
        let t3 = ControlEquivalenceTest::if_true(this as *mut ControlEquivalenceTest, b3);
        let f3 = ControlEquivalenceTest::if_false(this as *mut ControlEquivalenceTest, b3);
        let m1 = ControlEquivalenceTest::merge2(this as *mut ControlEquivalenceTest, t1, t2);
        let m2 = ControlEquivalenceTest::merge2(this as *mut ControlEquivalenceTest, m1, t3);
        let m3 = ControlEquivalenceTest::merge2(this as *mut ControlEquivalenceTest, m2, f3);
        ControlEquivalenceTest::compute_equivalence(this as *mut ControlEquivalenceTest, m3);
        {
            let mut n: [*mut Node; 3] = [b1, m3, start];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            194,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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
        {
            let mut n: [*mut Node; 1] = [t1];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            195,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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
        {
            let mut n: [*mut Node; 2] = [f1, b2];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            196,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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
        {
            let mut n: [*mut Node; 1] = [t2];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            197,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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
        {
            let mut n: [*mut Node; 2] = [f2, b3];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            198,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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
        {
            let mut n: [*mut Node; 1] = [t3];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            199,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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
        {
            let mut n: [*mut Node; 1] = [f3];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            200,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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
        {
            let mut n: [*mut Node; 1] = [m1];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            201,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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
        let mut n: [*mut Node; 1] = [m2];
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n),
                        &raw mut n as *mut *mut Node
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                        202,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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

pub static CONTROL_EQUIVALENCE_TEST_SWITCH1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_control_equivalence_test_switch1_test_test_info() {
    *CONTROL_EQUIVALENCE_TEST_SWITCH1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Switch1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                178,
            ))
            .0,
            get_type_id_control_equivalence_test(),
            SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                178,
            ),
            UniquePtrControlEquivalenceTestSwitch1Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ControlEquivalenceTestSwitch1Test>,
                    UniquePtrControlEquivalenceTestSwitch1Test,
                >(
                    TestFactoryImpl::<ControlEquivalenceTestSwitch1Test>::new_control_equivalence_test_switch1_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ControlEquivalenceTestSwitch1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlEquivalenceTest::construct(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) = rt::table!(CONTROL_EQUIVALENCE_TEST_SWITCH1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ControlEquivalenceTest::destroy(this as *mut ControlEquivalenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestSwitch1TestVtable {
    pub destroy: unsafe fn(*mut ControlEquivalenceTestSwitch1Test),
    pub delete: unsafe fn(*mut ControlEquivalenceTestSwitch1Test),
    pub set_up: unsafe fn(*mut ControlEquivalenceTestSwitch1Test),
    pub tear_down: unsafe fn(*mut ControlEquivalenceTestSwitch1Test),
    pub test_body: unsafe fn(*mut ControlEquivalenceTestSwitch1Test),
    pub setup: unsafe fn(*mut ControlEquivalenceTestSwitch1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONTROL_EQUIVALENCE_TEST_SWITCH1_TEST_VTABLE: rt::Const<(
    rt::VTable<ControlEquivalenceTestSwitch1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ControlEquivalenceTestSwitch1TestVtable {
        destroy: ControlEquivalenceTestSwitch1Test::destroy,
        delete: |p0| unsafe {
            ControlEquivalenceTestSwitch1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ControlEquivalenceTestSwitch1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestLoop1Test {
    pub base: ControlEquivalenceTest,
}

impl ControlEquivalenceTestLoop1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let l = ControlEquivalenceTest::loop2(this as *mut ControlEquivalenceTest, start);
        Node::replace_input(l, 1, l);
        ControlEquivalenceTest::compute_equivalence(this as *mut ControlEquivalenceTest, l);
        {
            let mut n: [*mut Node; 1] = [start];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            212,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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
        let mut n: [*mut Node; 1] = [l];
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n),
                        &raw mut n as *mut *mut Node
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                        213,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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

pub static CONTROL_EQUIVALENCE_TEST_LOOP1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_control_equivalence_test_loop1_test_test_info() {
    *CONTROL_EQUIVALENCE_TEST_LOOP1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Loop1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                206,
            ))
            .0,
            get_type_id_control_equivalence_test(),
            SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                206,
            ),
            UniquePtrControlEquivalenceTestLoop1Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ControlEquivalenceTestLoop1Test>,
                    UniquePtrControlEquivalenceTestLoop1Test,
                >(
                    TestFactoryImpl::<ControlEquivalenceTestLoop1Test>::new_control_equivalence_test_loop1_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ControlEquivalenceTestLoop1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlEquivalenceTest::construct(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) = rt::table!(CONTROL_EQUIVALENCE_TEST_LOOP1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ControlEquivalenceTest::destroy(this as *mut ControlEquivalenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestLoop1TestVtable {
    pub destroy: unsafe fn(*mut ControlEquivalenceTestLoop1Test),
    pub delete: unsafe fn(*mut ControlEquivalenceTestLoop1Test),
    pub set_up: unsafe fn(*mut ControlEquivalenceTestLoop1Test),
    pub tear_down: unsafe fn(*mut ControlEquivalenceTestLoop1Test),
    pub test_body: unsafe fn(*mut ControlEquivalenceTestLoop1Test),
    pub setup: unsafe fn(*mut ControlEquivalenceTestLoop1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONTROL_EQUIVALENCE_TEST_LOOP1_TEST_VTABLE: rt::Const<(rt::VTable<ControlEquivalenceTestLoop1TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ControlEquivalenceTestLoop1TestVtable {
            destroy: ControlEquivalenceTestLoop1Test::destroy,
            delete: |p0| unsafe {
                ControlEquivalenceTestLoop1Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ControlEquivalenceTestLoop1Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestLoop2Test {
    pub base: ControlEquivalenceTest,
}

impl ControlEquivalenceTestLoop2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let l = ControlEquivalenceTest::loop2(this as *mut ControlEquivalenceTest, start);
        let b = ControlEquivalenceTest::branch(this as *mut ControlEquivalenceTest, l);
        let t = ControlEquivalenceTest::if_true(this as *mut ControlEquivalenceTest, b);
        let f = ControlEquivalenceTest::if_false(this as *mut ControlEquivalenceTest, b);
        Node::replace_input(l, 1, t);
        ControlEquivalenceTest::compute_equivalence(this as *mut ControlEquivalenceTest, f);
        {
            let mut n: [*mut Node; 2] = [f, start];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_2, Message);
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t_2.p());
                        let a = t_2.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            226,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
        }
        {
            let mut n: [*mut Node; 1] = [t];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_2, Message);
                        rt::temp!(t_3, string);
                        rt::temp!(t_4, AssertHelper);
                        Message::construct(t_2.p());
                        let a = t_2.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_4.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            227,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_3.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_3.live()
                            }),
                        );
                        AssertHelper::assign(t_4.live(), a);
                    }
                    return;
                }
            }
        }
        let mut n: [*mut Node; 2] = [l, b];
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n),
                        &raw mut n as *mut *mut Node
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                        228,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
                return;
            }
        }
    }
}

pub static CONTROL_EQUIVALENCE_TEST_LOOP2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_control_equivalence_test_loop2_test_test_info() {
    *CONTROL_EQUIVALENCE_TEST_LOOP2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Loop2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                217,
            ))
            .0,
            get_type_id_control_equivalence_test(),
            SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                217,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                217,
            ),
            UniquePtrControlEquivalenceTestLoop2Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ControlEquivalenceTestLoop2Test>,
                    UniquePtrControlEquivalenceTestLoop2Test,
                >(
                    TestFactoryImpl::<ControlEquivalenceTestLoop2Test>::new_control_equivalence_test_loop2_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ControlEquivalenceTestLoop2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlEquivalenceTest::construct(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) = rt::table!(CONTROL_EQUIVALENCE_TEST_LOOP2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ControlEquivalenceTest::destroy(this as *mut ControlEquivalenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestLoop2TestVtable {
    pub destroy: unsafe fn(*mut ControlEquivalenceTestLoop2Test),
    pub delete: unsafe fn(*mut ControlEquivalenceTestLoop2Test),
    pub set_up: unsafe fn(*mut ControlEquivalenceTestLoop2Test),
    pub tear_down: unsafe fn(*mut ControlEquivalenceTestLoop2Test),
    pub test_body: unsafe fn(*mut ControlEquivalenceTestLoop2Test),
    pub setup: unsafe fn(*mut ControlEquivalenceTestLoop2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONTROL_EQUIVALENCE_TEST_LOOP2_TEST_VTABLE: rt::Const<(rt::VTable<ControlEquivalenceTestLoop2TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ControlEquivalenceTestLoop2TestVtable {
            destroy: ControlEquivalenceTestLoop2Test::destroy,
            delete: |p0| unsafe {
                ControlEquivalenceTestLoop2Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ControlEquivalenceTestLoop2Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestIrreducibleTest {
    pub base: ControlEquivalenceTest,
}

impl ControlEquivalenceTestIrreducibleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let start = TFGraph::start(GraphTest::graph(this as *mut GraphTest));
        let b1 = ControlEquivalenceTest::branch(this as *mut ControlEquivalenceTest, start);
        let t1 = ControlEquivalenceTest::if_true(this as *mut ControlEquivalenceTest, b1);
        let f1 = ControlEquivalenceTest::if_false(this as *mut ControlEquivalenceTest, b1);
        let lp = ControlEquivalenceTest::loop2(this as *mut ControlEquivalenceTest, f1);
        let m1 = ControlEquivalenceTest::merge2(this as *mut ControlEquivalenceTest, t1, lp);
        let b2 = ControlEquivalenceTest::branch(this as *mut ControlEquivalenceTest, m1);
        let t2 = ControlEquivalenceTest::if_true(this as *mut ControlEquivalenceTest, b2);
        let f2 = ControlEquivalenceTest::if_false(this as *mut ControlEquivalenceTest, b2);
        let m2 = ControlEquivalenceTest::merge2(this as *mut ControlEquivalenceTest, t2, f2);
        let b3 = ControlEquivalenceTest::branch(this as *mut ControlEquivalenceTest, m2);
        let t3 = ControlEquivalenceTest::if_true(this as *mut ControlEquivalenceTest, b3);
        let f3 = ControlEquivalenceTest::if_false(this as *mut ControlEquivalenceTest, b3);
        Node::replace_input(lp, 1, f3);
        ControlEquivalenceTest::compute_equivalence(this as *mut ControlEquivalenceTest, t3);
        {
            let mut n: [*mut Node; 3] = [b1, t3, start];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            249,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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
        {
            let mut n: [*mut Node; 1] = [t1];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            250,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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
        {
            let mut n: [*mut Node; 1] = [f1];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            251,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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
        {
            let mut n: [*mut Node; 4] = [m1, b2, m2, b3];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            252,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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
        {
            let mut n: [*mut Node; 1] = [t2];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            253,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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
        {
            let mut n: [*mut Node; 1] = [f2];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            254,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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
        {
            let mut n: [*mut Node; 1] = [f3];
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                            this as *mut ControlEquivalenceTest,
                            rt::len(&raw const n),
                            &raw mut n as *mut *mut Node
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                            255,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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
        let mut n: [*mut Node; 1] = [lp];
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ControlEquivalenceTest::is_equivalence_class(
                        this as *mut ControlEquivalenceTest,
                        rt::len(&raw const n),
                        &raw mut n as *mut *mut Node
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc"),
                        256,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".as_ptr(),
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

pub static CONTROL_EQUIVALENCE_TEST_IRREDUCIBLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_control_equivalence_test_irreducible_test_test_info() {
    *CONTROL_EQUIVALENCE_TEST_IRREDUCIBLE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Irreducible".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 232)).0, get_type_id_control_equivalence_test(), SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(), 232), SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(), 232), UniquePtrControlEquivalenceTestIrreducibleTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ControlEquivalenceTestIrreducibleTest>, UniquePtrControlEquivalenceTestIrreducibleTest>(TestFactoryImpl::<ControlEquivalenceTestIrreducibleTest>::new_control_equivalence_test_irreducible_test())).0) as *mut TestFactoryBase)
    };
}

impl ControlEquivalenceTestIrreducibleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlEquivalenceTest::construct(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) = rt::table!(CONTROL_EQUIVALENCE_TEST_IRREDUCIBLE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ControlEquivalenceTest::destroy(this as *mut ControlEquivalenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestIrreducibleTestVtable {
    pub destroy: unsafe fn(*mut ControlEquivalenceTestIrreducibleTest),
    pub delete: unsafe fn(*mut ControlEquivalenceTestIrreducibleTest),
    pub set_up: unsafe fn(*mut ControlEquivalenceTestIrreducibleTest),
    pub tear_down: unsafe fn(*mut ControlEquivalenceTestIrreducibleTest),
    pub test_body: unsafe fn(*mut ControlEquivalenceTestIrreducibleTest),
    pub setup: unsafe fn(*mut ControlEquivalenceTestIrreducibleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONTROL_EQUIVALENCE_TEST_IRREDUCIBLE_TEST_VTABLE: rt::Const<(
    rt::VTable<ControlEquivalenceTestIrreducibleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ControlEquivalenceTestIrreducibleTestVtable {
        destroy: ControlEquivalenceTestIrreducibleTest::destroy,
        delete: |p0| unsafe {
            ControlEquivalenceTestIrreducibleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ControlEquivalenceTestIrreducibleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
