// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/control-equivalence-unittest.cc

use std::ptr;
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
use crate::src::compiler::common_operator::BranchSemantics;
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::control_equivalence::ControlEquivalence;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::turbofan_graph_visualizer::{GraphAsJSON, as_json_tf_graph};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone_containers::{NodeVector, ZoneVector};
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_control_equivalence_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use rt::{Place as _, Ptr, Text as _};

macro_rules! assert_equivalence {
    ($this:expr, $a:expr, $n:literal) => {
        {
            let mut n: [Ptr<crate::src::compiler::node::Node>; 1] = [$a];
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($this.is_equivalence_class(rt::len(n.p()), n.p().cast())), expected_result: true });
            if !gtest_are_.to_bool() {
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    let a = crate::lib::string_view::string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc");
                    rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".p(), c"false".p(), c"true".p()));
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, a, $n, t_2.to_basic_string_view()));
                    t_3.assign(t);
                }
                return;
            }
        }
    };
    ($this:expr, $a:expr, $a_2:expr, $a_3:expr, $n:literal) => {
        {
            let mut n: [Ptr<crate::src::compiler::node::Node>; 3] = [$a, $a_2, $a_3];
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($this.is_equivalence_class(rt::len(n.p()), n.p().cast())), expected_result: true });
            if !gtest_are_.to_bool() {
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    let a = crate::lib::string_view::string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc");
                    rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".p(), c"false".p(), c"true".p()));
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, a, $n, t_2.to_basic_string_view()));
                    t_3.assign(t);
                }
                return;
            }
        }
    };
    ($this:expr, $a:expr, $a_2:expr, $n:literal) => {
        {
            let mut n: [Ptr<crate::src::compiler::node::Node>; 2] = [$a, $a_2];
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($this.is_equivalence_class(rt::len(n.p()), n.p().cast())), expected_result: true });
            if !gtest_are_.to_bool() {
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    let a = crate::lib::string_view::string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc");
                    rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".p(), c"false".p(), c"true".p()));
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, a, $n, t_2.to_basic_string_view()));
                    t_3.assign(t);
                }
                return;
            }
        }
    };
}
pub(crate) use assert_equivalence;

macro_rules! assert_equivalence_2 {
    ($this:expr, $a:expr, $n:literal) => {
        let mut n: [Ptr<crate::src::compiler::node::Node>; 1] = [$a];
        rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($this.is_equivalence_class(rt::len(n.p()), n.p().cast())), expected_result: true });
        if !gtest_are_.to_bool() {
            {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                let a = crate::lib::string_view::string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc");
                rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".p(), c"false".p(), c"true".p()));
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, a, $n, t_2.to_basic_string_view()));
                t_3.assign(t);
            }
            return;
        }
    };
}
pub(crate) use assert_equivalence_2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTest {
    pub base: GraphTest,
    pub all_nodes: NodeVector,
    pub classes: ZoneVector<usize>,
}

rt::derives!(ControlEquivalenceTest, base: GraphTest);

impl ControlEquivalenceTest {
    #[inline]
    pub unsafe fn destroy(&self) { GraphTest::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        GraphTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONTROL_EQUIVALENCE_TEST_VTABLE));
        self.m().all_nodes = NodeVector::new(self.zone());
        self.m().classes = ZoneVector::<usize>::new(self.zone());
        self.store(self.graph().start());
    }

    #[inline]
    pub unsafe fn compute_equivalence(&self, end_node: Ptr<Node>) {
        self.graph().set_end(self.graph().new_node_with_node(self.common().end(1), end_node));
        if V8_FLAGS.trace_turbo.to_value() {
            rt::local!(table = SourcePositionTable::construct(self.graph()));
            rt::local!(table2 = NodeOriginTable::construct(self.graph()));
            rt::object!(t = StdoutStream::construct());
            shl_3::<_, Ptr<GraphAsJSON>>(t, Ptr::to(&mut as_json_tf_graph(self.graph(), table, table2)));
        }
        let equivalence = ControlEquivalence::new(self.zone(), self.graph());
        equivalence.run(end_node);
        self.classes.resize_usize_usize(self.graph().node_count());
        for node in rt::values(self.all_nodes.begin_mut(), self.all_nodes.end_mut()) {
            *self.classes.index_mut(node.id() as usize).m() = equivalence.class_of(node);
        }
    }

    #[inline]
    pub unsafe fn is_equivalence_class(&self, length: usize, nodes: Ptr<Ptr<Node>>) -> bool {
        rt::local!(in_class = BitVector::construct_with_length(self.graph().node_count() as i32, self.zone()));
        let expected_class = *self.classes.index_mut((*nodes.add(0)).id() as usize);
        for i in 0..length {
            (*in_class).add((*nodes.add(i)).id() as i32);
        }
        for node in rt::values(self.all_nodes.begin_mut(), self.all_nodes.end_mut()) {
            if in_class.contains(node.id() as i32) {
                if *self.classes.index_mut(node.id() as usize) != expected_class {
                    return false;
                }
            } else if *self.classes.index_mut(node.id() as usize) == expected_class {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn value(&self) -> Ptr<Node> { self.number_constant(0.0) }

    #[inline]
    pub unsafe fn branch(&self, control: Ptr<Node>) -> Ptr<Node> {
        self.store(self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            self.value(),
            control,
        ))
    }

    #[inline]
    pub unsafe fn if_true(&self, control: Ptr<Node>) -> Ptr<Node> {
        self.store(self.graph().new_node_with_node(self.common().if_true(), control))
    }

    #[inline]
    pub unsafe fn if_false(&self, control: Ptr<Node>) -> Ptr<Node> {
        self.store(self.graph().new_node_with_node(self.common().if_false(), control))
    }

    #[inline]
    pub unsafe fn merge1(&self, control: Ptr<Node>) -> Ptr<Node> {
        self.store(self.graph().new_node_with_node(self.common().merge(1), control))
    }

    #[inline]
    pub unsafe fn merge2(&self, control1: Ptr<Node>, control2: Ptr<Node>) -> Ptr<Node> {
        self.store(self.graph().new_node_with_2_nodes(self.common().merge(2), control1, control2))
    }

    #[inline]
    pub unsafe fn loop2(&self, control: Ptr<Node>) -> Ptr<Node> {
        self.store(self.graph().new_node_with_2_nodes(
            self.common().loop_(2, Ptr::to(&mut FeedbackSource::new())),
            control,
            control,
        ))
    }

    #[inline]
    pub unsafe fn store(&self, node: Ptr<Node>) -> Ptr<Node> {
        self.all_nodes.push_back_copy(node.p());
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
        type_info: ptr::null(),
        slots: ControlEquivalenceTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

// -----------------------------------------------------------------------------
// Test cases.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestEmpty1Test {
    pub base: ControlEquivalenceTest,
}

rt::derives!(ControlEquivalenceTestEmpty1Test, base: ControlEquivalenceTest);

impl ControlEquivalenceTestEmpty1Test {
    pub unsafe fn test_body(&self) {
        let start = self.graph().start();
        self.compute_equivalence(start);
        assert_equivalence_2!(self, start, 111);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ControlEquivalenceTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Empty1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    107,
                ))
                .0,
            ),
            get_type_id_control_equivalence_test(),
            SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(),
                107,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(),
                107,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrControlEquivalenceTestEmpty1Test>(
                    TestFactoryImpl::<ControlEquivalenceTestEmpty1Test>::new_control_equivalence_test_empty1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ControlEquivalenceTestEmpty1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        ControlEquivalenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONTROL_EQUIVALENCE_TEST_EMPTY1_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // Test cases.
    }

    #[inline]
    pub unsafe fn destroy(&self) { ControlEquivalenceTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ControlEquivalenceTestEmpty1TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestEmpty2Test {
    pub base: ControlEquivalenceTest,
}

rt::derives!(ControlEquivalenceTestEmpty2Test, base: ControlEquivalenceTest);

impl ControlEquivalenceTestEmpty2Test {
    pub unsafe fn test_body(&self) {
        let start = self.graph().start();
        let merge1 = self.merge1(start);
        self.compute_equivalence(merge1);
        let mut n: [Ptr<Node>; 2] = [start, merge1];
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(self.is_equivalence_class(rt::len(n.p()), n.p().cast())),
                expected_result: true
            }
        );
        if !gtest_are_.to_bool() {
            {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::FatalFailure,
                        a,
                        120,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
            return;
        }
    }
}

pub static CONTROL_EQUIVALENCE_TEST_EMPTY2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_control_equivalence_test_empty2_test_test_info() {
    *CONTROL_EQUIVALENCE_TEST_EMPTY2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ControlEquivalenceTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Empty2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    115,
                ))
                .0,
            ),
            get_type_id_control_equivalence_test(),
            SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(),
                115,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(),
                115,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrControlEquivalenceTestEmpty2Test>(
                    TestFactoryImpl::<ControlEquivalenceTestEmpty2Test>::new_control_equivalence_test_empty2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ControlEquivalenceTestEmpty2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        ControlEquivalenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONTROL_EQUIVALENCE_TEST_EMPTY2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ControlEquivalenceTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ControlEquivalenceTestEmpty2TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestDiamond1Test {
    pub base: ControlEquivalenceTest,
}

rt::derives!(ControlEquivalenceTestDiamond1Test, base: ControlEquivalenceTest);

impl ControlEquivalenceTestDiamond1Test {
    pub unsafe fn test_body(&self) {
        let start = self.graph().start();
        let b = self.branch(start);
        let t = self.if_true(b);
        let f = self.if_false(b);
        let m = self.merge2(t, f);
        self.compute_equivalence(m);
        assert_equivalence!(self, b, m, start, 132);
        assert_equivalence!(self, f, 133);
        assert_equivalence_2!(self, t, 134);
    }
}

pub static CONTROL_EQUIVALENCE_TEST_DIAMOND1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_control_equivalence_test_diamond1_test_test_info() {
    *CONTROL_EQUIVALENCE_TEST_DIAMOND1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ControlEquivalenceTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Diamond1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    124,
                ))
                .0,
            ),
            get_type_id_control_equivalence_test(),
            SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(),
                124,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(),
                124,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrControlEquivalenceTestDiamond1Test>(
                    TestFactoryImpl::<ControlEquivalenceTestDiamond1Test>::new_control_equivalence_test_diamond1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ControlEquivalenceTestDiamond1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        ControlEquivalenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONTROL_EQUIVALENCE_TEST_DIAMOND1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ControlEquivalenceTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ControlEquivalenceTestDiamond1TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestDiamond2Test {
    pub base: ControlEquivalenceTest,
}

rt::derives!(ControlEquivalenceTestDiamond2Test, base: ControlEquivalenceTest);

impl ControlEquivalenceTestDiamond2Test {
    pub unsafe fn test_body(&self) {
        let start = self.graph().start();
        let b1 = self.branch(start);
        let t1 = self.if_true(b1);
        let f1 = self.if_false(b1);
        let b2 = self.branch(f1);
        let t2 = self.if_true(b2);
        let f2 = self.if_false(b2);
        let m2 = self.merge2(t2, f2);
        let m1 = self.merge2(t1, m2);
        self.compute_equivalence(m1);
        assert_equivalence!(self, b1, m1, start, 150);
        assert_equivalence!(self, t1, 151);
        assert_equivalence!(self, f1, b2, m2, 152);
        assert_equivalence!(self, t2, 153);
        assert_equivalence_2!(self, f2, 154);
    }
}

pub static CONTROL_EQUIVALENCE_TEST_DIAMOND2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_control_equivalence_test_diamond2_test_test_info() {
    *CONTROL_EQUIVALENCE_TEST_DIAMOND2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ControlEquivalenceTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Diamond2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    138,
                ))
                .0,
            ),
            get_type_id_control_equivalence_test(),
            SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(),
                138,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(),
                138,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrControlEquivalenceTestDiamond2Test>(
                    TestFactoryImpl::<ControlEquivalenceTestDiamond2Test>::new_control_equivalence_test_diamond2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ControlEquivalenceTestDiamond2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        ControlEquivalenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONTROL_EQUIVALENCE_TEST_DIAMOND2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ControlEquivalenceTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ControlEquivalenceTestDiamond2TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestDiamond3Test {
    pub base: ControlEquivalenceTest,
}

rt::derives!(ControlEquivalenceTestDiamond3Test, base: ControlEquivalenceTest);

impl ControlEquivalenceTestDiamond3Test {
    pub unsafe fn test_body(&self) {
        let start = self.graph().start();
        let b1 = self.branch(start);
        let t1 = self.if_true(b1);
        let f1 = self.if_false(b1);
        let m1 = self.merge2(t1, f1);
        let b2 = self.branch(m1);
        let t2 = self.if_true(b2);
        let f2 = self.if_false(b2);
        let m2 = self.merge2(t2, f2);
        self.compute_equivalence(m2);
        {
            let mut n: [Ptr<Node>; 5] = [b1, m1, b2, m2, start];
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        self.is_equivalence_class(rt::len(n.p()), n.p().cast())
                    ),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::FatalFailure,
                            a,
                            170,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
                return;
            }
        }
        assert_equivalence!(self, t1, 171);
        assert_equivalence!(self, f1, 172);
        assert_equivalence!(self, t2, 173);
        assert_equivalence_2!(self, f2, 174);
    }
}

pub static CONTROL_EQUIVALENCE_TEST_DIAMOND3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_control_equivalence_test_diamond3_test_test_info() {
    *CONTROL_EQUIVALENCE_TEST_DIAMOND3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ControlEquivalenceTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Diamond3".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    158,
                ))
                .0,
            ),
            get_type_id_control_equivalence_test(),
            SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(),
                158,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(),
                158,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrControlEquivalenceTestDiamond3Test>(
                    TestFactoryImpl::<ControlEquivalenceTestDiamond3Test>::new_control_equivalence_test_diamond3_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ControlEquivalenceTestDiamond3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        ControlEquivalenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONTROL_EQUIVALENCE_TEST_DIAMOND3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ControlEquivalenceTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ControlEquivalenceTestDiamond3TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestSwitch1Test {
    pub base: ControlEquivalenceTest,
}

rt::derives!(ControlEquivalenceTestSwitch1Test, base: ControlEquivalenceTest);

impl ControlEquivalenceTestSwitch1Test {
    pub unsafe fn test_body(&self) {
        let start = self.graph().start();
        let b1 = self.branch(start);
        let t1 = self.if_true(b1);
        let f1 = self.if_false(b1);
        let b2 = self.branch(f1);
        let t2 = self.if_true(b2);
        let f2 = self.if_false(b2);
        let b3 = self.branch(f2);
        let t3 = self.if_true(b3);
        let f3 = self.if_false(b3);
        let m1 = self.merge2(t1, t2);
        let m2 = self.merge2(m1, t3);
        let m3 = self.merge2(m2, f3);
        self.compute_equivalence(m3);
        assert_equivalence!(self, b1, m3, start, 194);
        assert_equivalence!(self, t1, 195);
        assert_equivalence!(self, f1, b2, 196);
        assert_equivalence!(self, t2, 197);
        assert_equivalence!(self, f2, b3, 198);
        assert_equivalence!(self, t3, 199);
        assert_equivalence!(self, f3, 200);
        assert_equivalence!(self, m1, 201);
        assert_equivalence_2!(self, m2, 202);
    }
}

pub static CONTROL_EQUIVALENCE_TEST_SWITCH1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_control_equivalence_test_switch1_test_test_info() {
    *CONTROL_EQUIVALENCE_TEST_SWITCH1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ControlEquivalenceTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Switch1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    178,
                ))
                .0,
            ),
            get_type_id_control_equivalence_test(),
            SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(),
                178,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(),
                178,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrControlEquivalenceTestSwitch1Test>(
                    TestFactoryImpl::<ControlEquivalenceTestSwitch1Test>::new_control_equivalence_test_switch1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ControlEquivalenceTestSwitch1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        ControlEquivalenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONTROL_EQUIVALENCE_TEST_SWITCH1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ControlEquivalenceTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ControlEquivalenceTestSwitch1TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestLoop1Test {
    pub base: ControlEquivalenceTest,
}

rt::derives!(ControlEquivalenceTestLoop1Test, base: ControlEquivalenceTest);

impl ControlEquivalenceTestLoop1Test {
    pub unsafe fn test_body(&self) {
        let start = self.graph().start();
        let l = self.loop2(start);
        l.replace_input(1, l);
        self.compute_equivalence(l);
        assert_equivalence!(self, start, 212);
        assert_equivalence_2!(self, l, 213);
    }
}

pub static CONTROL_EQUIVALENCE_TEST_LOOP1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_control_equivalence_test_loop1_test_test_info() {
    *CONTROL_EQUIVALENCE_TEST_LOOP1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ControlEquivalenceTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Loop1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    206,
                ))
                .0,
            ),
            get_type_id_control_equivalence_test(),
            SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(),
                206,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(),
                206,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrControlEquivalenceTestLoop1Test>(
                    TestFactoryImpl::<ControlEquivalenceTestLoop1Test>::new_control_equivalence_test_loop1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ControlEquivalenceTestLoop1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        ControlEquivalenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONTROL_EQUIVALENCE_TEST_LOOP1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ControlEquivalenceTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: ControlEquivalenceTestLoop1TestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestLoop2Test {
    pub base: ControlEquivalenceTest,
}

rt::derives!(ControlEquivalenceTestLoop2Test, base: ControlEquivalenceTest);

impl ControlEquivalenceTestLoop2Test {
    pub unsafe fn test_body(&self) {
        let start = self.graph().start();
        let l = self.loop2(start);
        let b = self.branch(l);
        let t = self.if_true(b);
        let f = self.if_false(b);
        l.replace_input(1, t);
        self.compute_equivalence(f);
        assert_equivalence!(self, f, start, 226);
        assert_equivalence!(self, t, 227);
        let mut n: [Ptr<Node>; 2] = [l, b];
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(self.is_equivalence_class(rt::len(n.p()), n.p().cast())),
                expected_result: true
            }
        );
        if !gtest_are_.to_bool() {
            {
                rt::object!(t_2 = Message::construct());
                let a = string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc");
                rt::object!(
                    string,
                    t_3 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_4 = AssertHelper::construct_string_view(
                        TestPartResultType::FatalFailure,
                        a,
                        228,
                        t_3.to_basic_string_view()
                    )
                );
                t_4.assign(t_2);
            }
            return;
        }
    }
}

pub static CONTROL_EQUIVALENCE_TEST_LOOP2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_control_equivalence_test_loop2_test_test_info() {
    *CONTROL_EQUIVALENCE_TEST_LOOP2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ControlEquivalenceTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Loop2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    217,
                ))
                .0,
            ),
            get_type_id_control_equivalence_test(),
            SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(),
                217,
            ),
            SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(),
                217,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrControlEquivalenceTestLoop2Test>(
                    TestFactoryImpl::<ControlEquivalenceTestLoop2Test>::new_control_equivalence_test_loop2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ControlEquivalenceTestLoop2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        ControlEquivalenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONTROL_EQUIVALENCE_TEST_LOOP2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ControlEquivalenceTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: ControlEquivalenceTestLoop2TestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlEquivalenceTestIrreducibleTest {
    pub base: ControlEquivalenceTest,
}

rt::derives!(ControlEquivalenceTestIrreducibleTest, base: ControlEquivalenceTest);

impl ControlEquivalenceTestIrreducibleTest {
    pub unsafe fn test_body(&self) {
        let start = self.graph().start();
        let b1 = self.branch(start);
        let t1 = self.if_true(b1);
        let f1 = self.if_false(b1);
        let lp = self.loop2(f1);
        let m1 = self.merge2(t1, lp);
        let b2 = self.branch(m1);
        let t2 = self.if_true(b2);
        let f2 = self.if_false(b2);
        let m2 = self.merge2(t2, f2);
        let b3 = self.branch(m2);
        let t3 = self.if_true(b3);
        let f3 = self.if_false(b3);
        lp.replace_input(1, f3);
        self.compute_equivalence(t3);
        assert_equivalence!(self, b1, t3, start, 249);
        assert_equivalence!(self, t1, 250);
        assert_equivalence!(self, f1, 251);
        {
            let mut n: [Ptr<Node>; 4] = [m1, b2, m2, b3];
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        self.is_equivalence_class(rt::len(n.p()), n.p().cast())
                    ),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/compiler/control-equivalence-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"IsEquivalenceClass((sizeof(ArraySizeHelper(__n))), __n)".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::FatalFailure,
                            a,
                            252,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
                return;
            }
        }
        assert_equivalence!(self, t2, 253);
        assert_equivalence!(self, f2, 254);
        assert_equivalence!(self, f3, 255);
        assert_equivalence_2!(self, lp, 256);
    }
}

pub static CONTROL_EQUIVALENCE_TEST_IRREDUCIBLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_control_equivalence_test_irreducible_test_test_info() {
    *CONTROL_EQUIVALENCE_TEST_IRREDUCIBLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ControlEquivalenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"Irreducible".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 232)).0), get_type_id_control_equivalence_test(), SuiteApiResolver::<ControlEquivalenceTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(), 232), SuiteApiResolver::<ControlEquivalenceTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/control-equivalence-unittest.cc".p(), 232), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrControlEquivalenceTestIrreducibleTest>(TestFactoryImpl::<ControlEquivalenceTestIrreducibleTest>::new_control_equivalence_test_irreducible_test())).0).release().cast())
    };
}

impl ControlEquivalenceTestIrreducibleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ControlEquivalenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONTROL_EQUIVALENCE_TEST_IRREDUCIBLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ControlEquivalenceTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ControlEquivalenceTestIrreducibleTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
