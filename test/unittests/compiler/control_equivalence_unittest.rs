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
use crate::lib::ostream::shl_4;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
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
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_control_equivalence_test;
use crate::test_::unittests::test_utils::{WithInternalIsolateMixinTestWithContext, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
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
pub struct ControlEquivalenceTest {
    pub base: GraphTest,
    pub all_nodes: ZoneVector<*mut Node>,
    pub classes: ZoneVector<usize>,
}

impl ControlEquivalenceTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphTest::destroy(this as *mut GraphTest); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTest::construct(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) = &raw const CONTROL_EQUIVALENCE_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).all_nodes =
            ZoneVector::<*mut Node>::new(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ));
        (*this).classes = ZoneVector::<usize>::new(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        ));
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
        if (*V8_FLAGS.p()).trace_turbo.to_bool() {
            rt::local!(table = SourcePositionTable::construct(GraphTest::graph(this as *mut GraphTest)));
            rt::local!(table2 = NodeOriginTable::construct(GraphTest::graph(this as *mut GraphTest)));
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl_4::<StdoutStream, *const GraphAsJSON>(
                    t.live(),
                    &as_json_tf_graph(GraphTest::graph(this as *mut GraphTest), table, table2),
                );
            }
        }
        let mut equivalence = ControlEquivalence::new(
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            GraphTest::graph(this as *mut GraphTest),
        );
        ControlEquivalence::run(&raw mut equivalence, end_node);
        ZoneVector::<usize>::resize_usize_usize(
            &raw mut (*this).classes,
            TFGraph::node_count(GraphTest::graph(this as *mut GraphTest)),
        );
        for node in rt::values(
            ZoneVector::<*mut Node>::begin(&raw mut (*this).all_nodes),
            ZoneVector::<*mut Node>::end(&raw mut (*this).all_nodes),
        ) {
            *ZoneVector::<usize>::index(&raw mut (*this).classes, Node::id(node) as usize) =
                ControlEquivalence::class_of(&raw mut equivalence, node);
        }
    }

    #[inline]
    pub unsafe fn is_equivalence_class(this: *mut Self, length: usize, nodes: *mut *mut Node) -> bool {
        rt::local!(
            in_class = BitVector::construct_with_length(
                TFGraph::node_count(GraphTest::graph(this as *mut GraphTest)) as i32,
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                )
            )
        );
        let expected_class = *ZoneVector::<usize>::index(&raw mut (*this).classes, Node::id(*nodes.add(0)) as usize);
        for i in 0..length {
            BitVector::add(in_class, Node::id(*nodes.add(i)) as i32);
        }
        for node in rt::values(
            ZoneVector::<*mut Node>::begin(&raw mut (*this).all_nodes),
            ZoneVector::<*mut Node>::end(&raw mut (*this).all_nodes),
        ) {
            if BitVector::contains(in_class, Node::id(node) as i32) {
                if *ZoneVector::<usize>::index(&raw mut (*this).classes, Node::id(node) as usize) != expected_class {
                    return false;
                }
            } else if *ZoneVector::<usize>::index(&raw mut (*this).classes, Node::id(node) as usize) == expected_class {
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
        ZoneVector::<*mut Node>::push_back(&raw mut (*this).all_nodes, &raw const node);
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        111,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrControlEquivalenceTestEmpty1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Empty1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    107,
                );
                t_2.live()
            },
            get_type_id_control_equivalence_test(),
            SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                107,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                107,
            ),
            UniquePtrControlEquivalenceTestEmpty1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ControlEquivalenceTestEmpty1Test>>(
                    TestFactoryImplVtable::<ControlEquivalenceTestEmpty1Test>::new_control_equivalence_test_empty1_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ControlEquivalenceTestEmpty1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlEquivalenceTest::construct(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) =
            &raw const CONTROL_EQUIVALENCE_TEST_EMPTY1_TEST_VTABLE.0.0.slots as *const rt::Table;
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        120,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrControlEquivalenceTestEmpty2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Empty2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    115,
                );
                t_2.live()
            },
            get_type_id_control_equivalence_test(),
            SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                115,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                115,
            ),
            UniquePtrControlEquivalenceTestEmpty2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ControlEquivalenceTestEmpty2Test>>(
                    TestFactoryImplVtable::<ControlEquivalenceTestEmpty2Test>::new_control_equivalence_test_empty2_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ControlEquivalenceTestEmpty2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlEquivalenceTest::construct(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) =
            &raw const CONTROL_EQUIVALENCE_TEST_EMPTY2_TEST_VTABLE.0.0.slots as *const rt::Table;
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
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t_2.p());
                        let a = t_2.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            132,
                            <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_3, basic_string<i8>);
                        rt::temp!(t_4, AssertHelper);
                        Message::construct(t_2.p());
                        let a = t_2.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_4.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            133,
                            <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        134,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrControlEquivalenceTestDiamond1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Diamond1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            get_type_id_control_equivalence_test(),
            SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                124,
            ),
            UniquePtrControlEquivalenceTestDiamond1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ControlEquivalenceTestDiamond1Test>>(TestFactoryImplVtable::<ControlEquivalenceTestDiamond1Test>::new_control_equivalence_test_diamond1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ControlEquivalenceTestDiamond1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlEquivalenceTest::construct(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) =
            &raw const CONTROL_EQUIVALENCE_TEST_DIAMOND1_TEST_VTABLE.0.0.slots as *const rt::Table;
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            150,
                            <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            151,
                            <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            152,
                            <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            153,
                            <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        154,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrControlEquivalenceTestDiamond2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Diamond2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    138,
                );
                t_2.live()
            },
            get_type_id_control_equivalence_test(),
            SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                138,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                138,
            ),
            UniquePtrControlEquivalenceTestDiamond2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ControlEquivalenceTestDiamond2Test>>(TestFactoryImplVtable::<ControlEquivalenceTestDiamond2Test>::new_control_equivalence_test_diamond2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ControlEquivalenceTestDiamond2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlEquivalenceTest::construct(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) =
            &raw const CONTROL_EQUIVALENCE_TEST_DIAMOND2_TEST_VTABLE.0.0.slots as *const rt::Table;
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            170,
                            <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            171,
                            <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            172,
                            <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            173,
                            <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        174,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrControlEquivalenceTestDiamond3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Diamond3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            get_type_id_control_equivalence_test(),
            SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                158,
            ),
            UniquePtrControlEquivalenceTestDiamond3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ControlEquivalenceTestDiamond3Test>>(TestFactoryImplVtable::<ControlEquivalenceTestDiamond3Test>::new_control_equivalence_test_diamond3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ControlEquivalenceTestDiamond3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlEquivalenceTest::construct(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) =
            &raw const CONTROL_EQUIVALENCE_TEST_DIAMOND3_TEST_VTABLE.0.0.slots as *const rt::Table;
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            194,
                            <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            195,
                            <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            196,
                            <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            197,
                            <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            198,
                            <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            199,
                            <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            200,
                            <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            201,
                            <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        202,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrControlEquivalenceTestSwitch1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Switch1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    178,
                );
                t_2.live()
            },
            get_type_id_control_equivalence_test(),
            SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                178,
            ),
            UniquePtrControlEquivalenceTestSwitch1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ControlEquivalenceTestSwitch1Test>>(TestFactoryImplVtable::<ControlEquivalenceTestSwitch1Test>::new_control_equivalence_test_switch1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ControlEquivalenceTestSwitch1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlEquivalenceTest::construct(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) =
            &raw const CONTROL_EQUIVALENCE_TEST_SWITCH1_TEST_VTABLE.0.0.slots as *const rt::Table;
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            212,
                            <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        213,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrControlEquivalenceTestLoop1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Loop1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            get_type_id_control_equivalence_test(),
            SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                206,
            ),
            UniquePtrControlEquivalenceTestLoop1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ControlEquivalenceTestLoop1Test>>(
                    TestFactoryImplVtable::<ControlEquivalenceTestLoop1Test>::new_control_equivalence_test_loop1_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ControlEquivalenceTestLoop1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlEquivalenceTest::construct(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) =
            &raw const CONTROL_EQUIVALENCE_TEST_LOOP1_TEST_VTABLE.0.0.slots as *const rt::Table;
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
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t_2.p());
                        let a = t_2.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            226,
                            <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_3, basic_string<i8>);
                        rt::temp!(t_4, AssertHelper);
                        Message::construct(t_2.p());
                        let a = t_2.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_4.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            227,
                            <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        228,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrControlEquivalenceTestLoop2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Loop2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    217,
                );
                t_2.live()
            },
            get_type_id_control_equivalence_test(),
            SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                217,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                217,
            ),
            UniquePtrControlEquivalenceTestLoop2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ControlEquivalenceTestLoop2Test>>(
                    TestFactoryImplVtable::<ControlEquivalenceTestLoop2Test>::new_control_equivalence_test_loop2_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ControlEquivalenceTestLoop2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlEquivalenceTest::construct(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) =
            &raw const CONTROL_EQUIVALENCE_TEST_LOOP2_TEST_VTABLE.0.0.slots as *const rt::Table;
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            249,
                            <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            250,
                            <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            251,
                            <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            252,
                            <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            253,
                            <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            254,
                            <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            255,
                            <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        256,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrControlEquivalenceTestIrreducibleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ControlEquivalenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Irreducible".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    232,
                );
                t_2.live()
            },
            get_type_id_control_equivalence_test(),
            SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                232,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".as_ptr(),
                232,
            ),
            UniquePtrControlEquivalenceTestIrreducibleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ControlEquivalenceTestIrreducibleTest>>(TestFactoryImplVtable::<ControlEquivalenceTestIrreducibleTest>::new_control_equivalence_test_irreducible_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ControlEquivalenceTestIrreducibleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ControlEquivalenceTest::construct(this as *mut ControlEquivalenceTest);
        *(this as *mut *const rt::Table) =
            &raw const CONTROL_EQUIVALENCE_TEST_IRREDUCIBLE_TEST_VTABLE.0.0.slots as *const rt::Table;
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
