// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/state-values-utils-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrStateValuesIteratorTestBuildTreeIdenticalTest,
    UniquePtrStateValuesIteratorTestBuildTreeWithLivenessIdenticalTest,
    UniquePtrStateValuesIteratorTestEmptyIterationTest, UniquePtrStateValuesIteratorTestNestedIterationTest,
    UniquePtrStateValuesIteratorTestSimpleIterationTest, UniquePtrStateValuesIteratorTestTreeFromVectorTest,
    UniquePtrStateValuesIteratorTestTreeFromVectorWithLivenessTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::bytecode_liveness_map::BytecodeLivenessState;
use crate::src::compiler::common_operator::SparseInputMask;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::state_values_utils::{StateValuesAccess, StateValuesCache};
use crate::src::zone::zone_containers::NodeVector;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::is_int32_constant;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_state_values_iterator_test;
use crate::test_::unittests::test_utils::TestWithNativeContext;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq_2, expect_eq_5,
    expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTest {
    pub base: GraphTest,
}

rt::derives!(StateValuesIteratorTest, base: GraphTest);

impl StateValuesIteratorTest {
    #[inline]
    pub unsafe fn destroy(&self) { GraphTest::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        GraphTest::construct(self, 3);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STATE_VALUES_ITERATOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn state_values_from_vector(&self, nodes: Ptr<NodeVector>) -> Ptr<Node> {
        let count = nodes.size() as i32;
        self.graph().new_node_with_input_count(
            self.common().state_values(count, SparseInputMask::dense()),
            count,
            if count == 0 { Ptr::null() } else { nodes.front_mut() },
            false,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTestVtable {
    pub destroy: unsafe fn(*mut StateValuesIteratorTest),
    pub delete: unsafe fn(*mut StateValuesIteratorTest),
    pub set_up: unsafe fn(*mut StateValuesIteratorTest),
    pub tear_down: unsafe fn(*mut StateValuesIteratorTest),
    pub test_body: unsafe fn(*mut StateValuesIteratorTest),
    pub setup: unsafe fn(*mut StateValuesIteratorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATE_VALUES_ITERATOR_TEST_VTABLE: rt::Const<(rt::VTable<StateValuesIteratorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StateValuesIteratorTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTestSimpleIterationTest {
    pub base: StateValuesIteratorTest,
}

rt::derives!(StateValuesIteratorTestSimpleIterationTest, base: StateValuesIteratorTest);

impl StateValuesIteratorTestSimpleIterationTest {
    pub unsafe fn test_body(&self) {
        let mut inputs = NodeVector::new(self.zone());
        let count: i32 = 10;
        for i in 0..count {
            inputs.push_back(Ptr::to(&mut self.int32_constant(i)));
        }
        let state_values = self.state_values_from_vector(inputs.p());
        let mut i: i32 = 0;
        let range = StateValuesAccess::new(state_values);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end.p()) {
            let node = begin.deref();
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::object!(Matcher<i32>, t = <Matcher<i32>>::construct_from_value(i));
                    rt::object!(Matcher<Ptr<Node>>, t_2 = is_int32_constant(t));
                    rt::object!(
                        PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                        t_3 = make_predicate_formatter_from_matcher(t_2)
                    );
                    t_3.call(gtest_ar.p(), c"node.node".p(), node.node.p());
                }
                let _gtest_ar = rt::guard(gtest_ar.p());
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(),
                            39,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            i = i.wrapping_add(1);
            begin.inc();
        }
        expect_eq_2!(
            count.p(),
            i.p(),
            i32,
            i32,
            c"count",
            c"i",
            c"../../test/unittests/compiler/state-values-utils-unittest.cc",
            42
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StateValuesIteratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleIteration".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 30)).0), get_type_id_state_values_iterator_test(), SuiteApiResolver::<StateValuesIteratorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(), 30), SuiteApiResolver::<StateValuesIteratorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(), 30), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStateValuesIteratorTestSimpleIterationTest>(TestFactoryImpl::<StateValuesIteratorTestSimpleIterationTest>::new_state_values_iterator_test_simple_iteration_test())).0).release().cast())
    };
}

impl StateValuesIteratorTestSimpleIterationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StateValuesIteratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STATE_VALUES_ITERATOR_TEST_SIMPLE_ITERATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StateValuesIteratorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTestSimpleIterationTestVtable {
    pub destroy: unsafe fn(*mut StateValuesIteratorTestSimpleIterationTest),
    pub delete: unsafe fn(*mut StateValuesIteratorTestSimpleIterationTest),
    pub set_up: unsafe fn(*mut StateValuesIteratorTestSimpleIterationTest),
    pub tear_down: unsafe fn(*mut StateValuesIteratorTestSimpleIterationTest),
    pub test_body: unsafe fn(*mut StateValuesIteratorTestSimpleIterationTest),
    pub setup: unsafe fn(*mut StateValuesIteratorTestSimpleIterationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATE_VALUES_ITERATOR_TEST_SIMPLE_ITERATION_TEST_VTABLE: rt::Const<(
    rt::VTable<StateValuesIteratorTestSimpleIterationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StateValuesIteratorTestSimpleIterationTestVtable {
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
pub struct StateValuesIteratorTestEmptyIterationTest {
    pub base: StateValuesIteratorTest,
}

rt::derives!(StateValuesIteratorTestEmptyIterationTest, base: StateValuesIteratorTest);

impl StateValuesIteratorTestEmptyIterationTest {
    pub unsafe fn test_body(&self) {
        let mut inputs = NodeVector::new(self.zone());
        let state_values = self.state_values_from_vector(inputs.p());
        let mut empty = true;
        let range = StateValuesAccess::new(state_values);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end.p()) {
            begin.deref();
            empty = false;
            begin.inc();
        }
        expect_true_2!(empty, c"../../test/unittests/compiler/state-values-utils-unittest.cc", c"empty", 54);
    }
}

pub static STATE_VALUES_ITERATOR_TEST_EMPTY_ITERATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_state_values_iterator_test_empty_iteration_test_test_info() {
    *STATE_VALUES_ITERATOR_TEST_EMPTY_ITERATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StateValuesIteratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"EmptyIteration".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 46)).0), get_type_id_state_values_iterator_test(), SuiteApiResolver::<StateValuesIteratorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(), 46), SuiteApiResolver::<StateValuesIteratorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(), 46), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStateValuesIteratorTestEmptyIterationTest>(TestFactoryImpl::<StateValuesIteratorTestEmptyIterationTest>::new_state_values_iterator_test_empty_iteration_test())).0).release().cast())
    };
}

impl StateValuesIteratorTestEmptyIterationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StateValuesIteratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STATE_VALUES_ITERATOR_TEST_EMPTY_ITERATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StateValuesIteratorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTestEmptyIterationTestVtable {
    pub destroy: unsafe fn(*mut StateValuesIteratorTestEmptyIterationTest),
    pub delete: unsafe fn(*mut StateValuesIteratorTestEmptyIterationTest),
    pub set_up: unsafe fn(*mut StateValuesIteratorTestEmptyIterationTest),
    pub tear_down: unsafe fn(*mut StateValuesIteratorTestEmptyIterationTest),
    pub test_body: unsafe fn(*mut StateValuesIteratorTestEmptyIterationTest),
    pub setup: unsafe fn(*mut StateValuesIteratorTestEmptyIterationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATE_VALUES_ITERATOR_TEST_EMPTY_ITERATION_TEST_VTABLE: rt::Const<(
    rt::VTable<StateValuesIteratorTestEmptyIterationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StateValuesIteratorTestEmptyIterationTestVtable {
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
pub struct StateValuesIteratorTestNestedIterationTest {
    pub base: StateValuesIteratorTest,
}

rt::derives!(StateValuesIteratorTestNestedIterationTest, base: StateValuesIteratorTest);

impl StateValuesIteratorTestNestedIterationTest {
    pub unsafe fn test_body(&self) {
        let mut inputs = NodeVector::new(self.zone());
        let mut count: i32 = 0;
        for i in 0..8i32 {
            if i == 2 {
                // Single nested in index 2.
                let mut nested_inputs = NodeVector::new(self.zone());
                for _ in 0..8i32 {
                    nested_inputs.push_back(Ptr::to(&mut self.int32_constant({
                        let v = count;
                        count = v.wrapping_add(1);
                        v
                    })));
                }
                inputs.push_back(Ptr::to(&mut self.state_values_from_vector(nested_inputs.p())));
            } else if i == 5 {
                // Double nested at index 5.
                let mut nested_inputs = NodeVector::new(self.zone());
                for j in 0..8i32 {
                    if j == 7 {
                        let mut doubly_nested_inputs = NodeVector::new(self.zone());
                        for _ in 0..2i32 {
                            doubly_nested_inputs.push_back(Ptr::to(&mut self.int32_constant({
                                let v = count;
                                count = v.wrapping_add(1);
                                v
                            })));
                        }
                        nested_inputs.push_back(Ptr::to(&mut self.state_values_from_vector(doubly_nested_inputs.p())));
                    } else {
                        nested_inputs.push_back(Ptr::to(&mut self.int32_constant({
                            let v = count;
                            count = v.wrapping_add(1);
                            v
                        })));
                    }
                }
                inputs.push_back(Ptr::to(&mut self.state_values_from_vector(nested_inputs.p())));
            } else {
                inputs.push_back(Ptr::to(&mut self.int32_constant({
                    let v = count;
                    count = v.wrapping_add(1);
                    v
                })));
            }
        }
        let state_values = self.state_values_from_vector(inputs.p());
        let mut i: i32 = 0;
        let range = StateValuesAccess::new(state_values);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end.p()) {
            let node = begin.deref();
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::object!(Matcher<i32>, t = <Matcher<i32>>::construct_from_value(i));
                    rt::object!(Matcher<Ptr<Node>>, t_2 = is_int32_constant(t));
                    rt::object!(
                        PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                        t_3 = make_predicate_formatter_from_matcher(t_2)
                    );
                    t_3.call(gtest_ar.p(), c"node.node".p(), node.node.p());
                }
                let _gtest_ar = rt::guard(gtest_ar.p());
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(),
                            91,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            i = i.wrapping_add(1);
            begin.inc();
        }
        expect_eq_2!(
            count.p(),
            i.p(),
            i32,
            i32,
            c"count",
            c"i",
            c"../../test/unittests/compiler/state-values-utils-unittest.cc",
            94
        );
    }
}

pub static STATE_VALUES_ITERATOR_TEST_NESTED_ITERATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_state_values_iterator_test_nested_iteration_test_test_info() {
    *STATE_VALUES_ITERATOR_TEST_NESTED_ITERATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StateValuesIteratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"NestedIteration".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 58)).0), get_type_id_state_values_iterator_test(), SuiteApiResolver::<StateValuesIteratorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(), 58), SuiteApiResolver::<StateValuesIteratorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(), 58), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStateValuesIteratorTestNestedIterationTest>(TestFactoryImpl::<StateValuesIteratorTestNestedIterationTest>::new_state_values_iterator_test_nested_iteration_test())).0).release().cast())
    };
}

impl StateValuesIteratorTestNestedIterationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StateValuesIteratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STATE_VALUES_ITERATOR_TEST_NESTED_ITERATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StateValuesIteratorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTestNestedIterationTestVtable {
    pub destroy: unsafe fn(*mut StateValuesIteratorTestNestedIterationTest),
    pub delete: unsafe fn(*mut StateValuesIteratorTestNestedIterationTest),
    pub set_up: unsafe fn(*mut StateValuesIteratorTestNestedIterationTest),
    pub tear_down: unsafe fn(*mut StateValuesIteratorTestNestedIterationTest),
    pub test_body: unsafe fn(*mut StateValuesIteratorTestNestedIterationTest),
    pub setup: unsafe fn(*mut StateValuesIteratorTestNestedIterationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATE_VALUES_ITERATOR_TEST_NESTED_ITERATION_TEST_VTABLE: rt::Const<(
    rt::VTable<StateValuesIteratorTestNestedIterationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StateValuesIteratorTestNestedIterationTestVtable {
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
pub struct StateValuesIteratorTestTreeFromVectorTest {
    pub base: StateValuesIteratorTest,
}

rt::derives!(StateValuesIteratorTestTreeFromVectorTest, base: StateValuesIteratorTest);

impl StateValuesIteratorTestTreeFromVectorTest {
    pub unsafe fn test_body(&self) {
        let mut sizes: [i32; 6] = [0, 1, 2, 100, 5000, 30000];
        for count in rt::values_in(sizes.p()) {
            let mut count_done = false;
            while !count_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(),
                        100,
                        t.shl_i8_array::<6>(Ptr::new(rt::literal(b"count\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(count),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !count_done {
                    {
                        rt::local!(javascript = JSOperatorBuilder::construct(self.zone()));
                        rt::local!(
                            machine = MachineOperatorBuilder::construct(
                                self.zone(),
                                MachineType::PointerRepresentation(),
                                MachineOperatorBuilder::NO_FLAGS,
                                AlignmentRequirements::full_unaligned_access_support()
                            )
                        );
                        rt::object!(
                            jsgraph = JSGraph::construct(
                                TestWithNativeContext::isolate(self),
                                self.graph(),
                                self.common(),
                                javascript,
                                Ptr::null(),
                                machine
                            )
                        );
                        // Generate the input vector.
                        let inputs = NodeVector::new(self.zone());
                        for i in 0..count {
                            inputs.push_back(Ptr::to(&mut self.int32_constant(i)));
                        }
                        // Build the tree.
                        rt::local!(builder = StateValuesCache::construct(jsgraph));
                        let values_node = builder.get_node_for_values(
                            if inputs.size() == 0 { Ptr::null() } else { inputs.front_mut() },
                            inputs.size(),
                            Ptr::null(),
                        );
                        // Check the tree contents with vector.
                        let mut i: i32 = 0;
                        let range = StateValuesAccess::new(values_node);
                        let begin = range.begin();
                        let end = range.end();
                        while begin.ne(end.p()) {
                            let node = begin.deref();
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                {
                                    rt::object!(Matcher<i32>, t = <Matcher<i32>>::construct_from_value(i));
                                    rt::object!(Matcher<Ptr<Node>>, t_3 = is_int32_constant(t));
                                    rt::object!(
                                        PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                        t_2 = make_predicate_formatter_from_matcher(t_3)
                                    );
                                    t_2.call(gtest_ar.p(), c"node.node".p(), node.node.p());
                                }
                                let _gtest_ar = rt::guard(gtest_ar.p());
                                if !gtest_ar.to_bool() {
                                    rt::object!(t = Message::construct());
                                    rt::object!(
                                        t_2 = AssertHelper::construct(
                                            TestPartResultType::NonFatalFailure,
                                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(),
                                            121,
                                            gtest_ar.failure_message()
                                        )
                                    );
                                    t_2.assign(t);
                                }
                            }
                            i = i.wrapping_add(1);
                            begin.inc();
                        }
                        expect_eq_2!(
                            Ptr::to(&mut inputs.size()),
                            Ptr::to(&mut (i as usize)),
                            usize,
                            usize,
                            c"inputs.size()",
                            c"static_cast<size_t>(i)",
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc",
                            124
                        );
                    }
                    count_done = true;
                }
            }
        }
    }
}

pub static STATE_VALUES_ITERATOR_TEST_TREE_FROM_VECTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_state_values_iterator_test_tree_from_vector_test_test_info() {
    *STATE_VALUES_ITERATOR_TEST_TREE_FROM_VECTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StateValuesIteratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"TreeFromVector".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 98)).0), get_type_id_state_values_iterator_test(), SuiteApiResolver::<StateValuesIteratorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(), 98), SuiteApiResolver::<StateValuesIteratorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(), 98), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStateValuesIteratorTestTreeFromVectorTest>(TestFactoryImpl::<StateValuesIteratorTestTreeFromVectorTest>::new_state_values_iterator_test_tree_from_vector_test())).0).release().cast())
    };
}

impl StateValuesIteratorTestTreeFromVectorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StateValuesIteratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STATE_VALUES_ITERATOR_TEST_TREE_FROM_VECTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StateValuesIteratorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTestTreeFromVectorTestVtable {
    pub destroy: unsafe fn(*mut StateValuesIteratorTestTreeFromVectorTest),
    pub delete: unsafe fn(*mut StateValuesIteratorTestTreeFromVectorTest),
    pub set_up: unsafe fn(*mut StateValuesIteratorTestTreeFromVectorTest),
    pub tear_down: unsafe fn(*mut StateValuesIteratorTestTreeFromVectorTest),
    pub test_body: unsafe fn(*mut StateValuesIteratorTestTreeFromVectorTest),
    pub setup: unsafe fn(*mut StateValuesIteratorTestTreeFromVectorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATE_VALUES_ITERATOR_TEST_TREE_FROM_VECTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<StateValuesIteratorTestTreeFromVectorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StateValuesIteratorTestTreeFromVectorTestVtable {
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
pub struct StateValuesIteratorTestTreeFromVectorWithLivenessTest {
    pub base: StateValuesIteratorTest,
}

rt::derives!(StateValuesIteratorTestTreeFromVectorWithLivenessTest, base: StateValuesIteratorTest);

impl StateValuesIteratorTestTreeFromVectorWithLivenessTest {
    pub unsafe fn test_body(&self) {
        let mut sizes: [i32; 6] = [0, 1, 2, 100, 5000, 30000];
        for count in rt::values_in(sizes.p()) {
            let mut count_done = false;
            while !count_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(),
                        130,
                        t.shl_i8_array::<6>(Ptr::new(rt::literal(b"count\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(count),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !count_done {
                    {
                        rt::local!(javascript = JSOperatorBuilder::construct(self.zone()));
                        rt::local!(
                            machine = MachineOperatorBuilder::construct(
                                self.zone(),
                                MachineType::PointerRepresentation(),
                                MachineOperatorBuilder::NO_FLAGS,
                                AlignmentRequirements::full_unaligned_access_support()
                            )
                        );
                        rt::object!(
                            jsgraph = JSGraph::construct(
                                TestWithNativeContext::isolate(self),
                                self.graph(),
                                self.common(),
                                javascript,
                                Ptr::null(),
                                machine
                            )
                        );
                        // Generate the input vector.
                        let inputs = NodeVector::new(self.zone());
                        for i in 0..count {
                            inputs.push_back(Ptr::to(&mut self.int32_constant(i)));
                        }
                        // Generate the input liveness.
                        rt::local!(liveness = BytecodeLivenessState::construct(count, self.zone()));
                        for i in 0..count {
                            if i % 3 == 0 {
                                liveness.mark_register_live(i);
                            }
                        }
                        // Build the tree.
                        rt::local!(builder = StateValuesCache::construct(jsgraph));
                        let values_node = builder.get_node_for_values(
                            if inputs.size() == 0 { Ptr::null() } else { inputs.front_mut() },
                            inputs.size(),
                            liveness,
                        );
                        // Check the tree contents with vector.
                        let mut i: i32 = 0;
                        let it = StateValuesAccess::new(values_node).begin();
                        while !it.done() {
                            if liveness.register_is_live(i) {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                {
                                    rt::object!(Matcher<i32>, t = <Matcher<i32>>::construct_from_value(i));
                                    rt::object!(Matcher<Ptr<Node>>, t_3 = is_int32_constant(t));
                                    rt::object!(
                                        PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                        t_2 = make_predicate_formatter_from_matcher(t_3)
                                    );
                                    t_2.call(gtest_ar.p(), c"it.node()".p(), Ptr::to(&mut it.node()));
                                }
                                let _gtest_ar = rt::guard(gtest_ar.p());
                                if !gtest_ar.to_bool() {
                                    rt::object!(t = Message::construct());
                                    rt::object!(
                                        t_2 = AssertHelper::construct(
                                            TestPartResultType::NonFatalFailure,
                                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(),
                                            161,
                                            gtest_ar.failure_message()
                                        )
                                    );
                                    t_2.assign(t);
                                }
                            } else {
                                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<Node>(c"it.node()".p(), c"nullptr".p(), Ptr::to(&mut it.node()), Ptr::to(&mut Ptr::null())));
                                if !gtest_ar.to_bool() {
                                    rt::object!(t = Message::construct());
                                    rt::object!(
                                        t_2 = AssertHelper::construct(
                                            TestPartResultType::NonFatalFailure,
                                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(),
                                            163,
                                            gtest_ar.failure_message()
                                        )
                                    );
                                    t_2.assign(t);
                                }
                            }
                            i = i.wrapping_add(1);
                            it.inc();
                        }
                        expect_eq_2!(
                            Ptr::to(&mut inputs.size()),
                            Ptr::to(&mut (i as usize)),
                            usize,
                            usize,
                            c"inputs.size()",
                            c"static_cast<size_t>(i)",
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc",
                            167
                        );
                    }
                    count_done = true;
                }
            }
        }
    }
}

pub static STATE_VALUES_ITERATOR_TEST_TREE_FROM_VECTOR_WITH_LIVENESS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_state_values_iterator_test_tree_from_vector_with_liveness_test_test_info() {
    *STATE_VALUES_ITERATOR_TEST_TREE_FROM_VECTOR_WITH_LIVENESS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StateValuesIteratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"TreeFromVectorWithLiveness".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 128)).0), get_type_id_state_values_iterator_test(), SuiteApiResolver::<StateValuesIteratorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(), 128), SuiteApiResolver::<StateValuesIteratorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(), 128), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStateValuesIteratorTestTreeFromVectorWithLivenessTest>(TestFactoryImpl::<StateValuesIteratorTestTreeFromVectorWithLivenessTest>::new_state_values_iterator_test_tree_from_vector_with_liveness_test())).0).release().cast())
    };
}

impl StateValuesIteratorTestTreeFromVectorWithLivenessTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StateValuesIteratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STATE_VALUES_ITERATOR_TEST_TREE_FROM_VECTOR_WITH_LIVENESS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StateValuesIteratorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTestTreeFromVectorWithLivenessTestVtable {
    pub destroy: unsafe fn(*mut StateValuesIteratorTestTreeFromVectorWithLivenessTest),
    pub delete: unsafe fn(*mut StateValuesIteratorTestTreeFromVectorWithLivenessTest),
    pub set_up: unsafe fn(*mut StateValuesIteratorTestTreeFromVectorWithLivenessTest),
    pub tear_down: unsafe fn(*mut StateValuesIteratorTestTreeFromVectorWithLivenessTest),
    pub test_body: unsafe fn(*mut StateValuesIteratorTestTreeFromVectorWithLivenessTest),
    pub setup:
        unsafe fn(*mut StateValuesIteratorTestTreeFromVectorWithLivenessTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATE_VALUES_ITERATOR_TEST_TREE_FROM_VECTOR_WITH_LIVENESS_TEST_VTABLE: rt::Const<(
    rt::VTable<StateValuesIteratorTestTreeFromVectorWithLivenessTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StateValuesIteratorTestTreeFromVectorWithLivenessTestVtable {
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
pub struct StateValuesIteratorTestBuildTreeIdenticalTest {
    pub base: StateValuesIteratorTest,
}

rt::derives!(StateValuesIteratorTestBuildTreeIdenticalTest, base: StateValuesIteratorTest);

impl StateValuesIteratorTestBuildTreeIdenticalTest {
    pub unsafe fn test_body(&self) {
        let mut sizes: [i32; 6] = [0, 1, 2, 100, 5000, 30000];
        for count in rt::values_in(sizes.p()) {
            let mut count_done = false;
            while !count_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(),
                        173,
                        t.shl_i8_array::<6>(Ptr::new(rt::literal(b"count\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(count),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !count_done {
                    {
                        rt::local!(javascript = JSOperatorBuilder::construct(self.zone()));
                        rt::local!(
                            machine = MachineOperatorBuilder::construct(
                                self.zone(),
                                MachineType::PointerRepresentation(),
                                MachineOperatorBuilder::NO_FLAGS,
                                AlignmentRequirements::full_unaligned_access_support()
                            )
                        );
                        rt::object!(
                            jsgraph = JSGraph::construct(
                                TestWithNativeContext::isolate(self),
                                self.graph(),
                                self.common(),
                                javascript,
                                Ptr::null(),
                                machine
                            )
                        );
                        // Generate the input vector.
                        let inputs = NodeVector::new(self.zone());
                        for i in 0..count {
                            inputs.push_back(Ptr::to(&mut self.int32_constant(i)));
                        }
                        // Build two trees from the same data.
                        rt::local!(builder = StateValuesCache::construct(jsgraph));
                        let node1 = builder.get_node_for_values(
                            if inputs.size() == 0 { Ptr::null() } else { inputs.front_mut() },
                            inputs.size(),
                            Ptr::null(),
                        );
                        let node2 = builder.get_node_for_values(
                            if inputs.size() == 0 { Ptr::null() } else { inputs.front_mut() },
                            inputs.size(),
                            Ptr::null(),
                        );
                        // The trees should be equal since the data was the same.
                        expect_eq_5!(
                            node1.p(),
                            node2.p(),
                            c"node1",
                            c"node2",
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc",
                            195
                        );
                    }
                    count_done = true;
                }
            }
        }
    }
}

pub static STATE_VALUES_ITERATOR_TEST_BUILD_TREE_IDENTICAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_state_values_iterator_test_build_tree_identical_test_test_info() {
    *STATE_VALUES_ITERATOR_TEST_BUILD_TREE_IDENTICAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StateValuesIteratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"BuildTreeIdentical".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 171)).0), get_type_id_state_values_iterator_test(), SuiteApiResolver::<StateValuesIteratorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(), 171), SuiteApiResolver::<StateValuesIteratorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(), 171), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStateValuesIteratorTestBuildTreeIdenticalTest>(TestFactoryImpl::<StateValuesIteratorTestBuildTreeIdenticalTest>::new_state_values_iterator_test_build_tree_identical_test())).0).release().cast())
    };
}

impl StateValuesIteratorTestBuildTreeIdenticalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StateValuesIteratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STATE_VALUES_ITERATOR_TEST_BUILD_TREE_IDENTICAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StateValuesIteratorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTestBuildTreeIdenticalTestVtable {
    pub destroy: unsafe fn(*mut StateValuesIteratorTestBuildTreeIdenticalTest),
    pub delete: unsafe fn(*mut StateValuesIteratorTestBuildTreeIdenticalTest),
    pub set_up: unsafe fn(*mut StateValuesIteratorTestBuildTreeIdenticalTest),
    pub tear_down: unsafe fn(*mut StateValuesIteratorTestBuildTreeIdenticalTest),
    pub test_body: unsafe fn(*mut StateValuesIteratorTestBuildTreeIdenticalTest),
    pub setup: unsafe fn(*mut StateValuesIteratorTestBuildTreeIdenticalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATE_VALUES_ITERATOR_TEST_BUILD_TREE_IDENTICAL_TEST_VTABLE: rt::Const<(
    rt::VTable<StateValuesIteratorTestBuildTreeIdenticalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StateValuesIteratorTestBuildTreeIdenticalTestVtable {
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
pub struct StateValuesIteratorTestBuildTreeWithLivenessIdenticalTest {
    pub base: StateValuesIteratorTest,
}

rt::derives!(StateValuesIteratorTestBuildTreeWithLivenessIdenticalTest, base: StateValuesIteratorTest);

impl StateValuesIteratorTestBuildTreeWithLivenessIdenticalTest {
    pub unsafe fn test_body(&self) {
        let mut sizes: [i32; 6] = [0, 1, 2, 100, 5000, 30000];
        for count in rt::values_in(sizes.p()) {
            let mut count_done = false;
            while !count_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(),
                        201,
                        t.shl_i8_array::<6>(Ptr::new(rt::literal(b"count\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(count),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !count_done {
                    {
                        rt::local!(javascript = JSOperatorBuilder::construct(self.zone()));
                        rt::local!(
                            machine = MachineOperatorBuilder::construct(
                                self.zone(),
                                MachineType::PointerRepresentation(),
                                MachineOperatorBuilder::NO_FLAGS,
                                AlignmentRequirements::full_unaligned_access_support()
                            )
                        );
                        rt::object!(
                            jsgraph = JSGraph::construct(
                                TestWithNativeContext::isolate(self),
                                self.graph(),
                                self.common(),
                                javascript,
                                Ptr::null(),
                                machine
                            )
                        );
                        // Generate the input vector.
                        let inputs = NodeVector::new(self.zone());
                        for i in 0..count {
                            inputs.push_back(Ptr::to(&mut self.int32_constant(i)));
                        }
                        // Generate the input liveness.
                        rt::local!(liveness = BytecodeLivenessState::construct(count, self.zone()));
                        for i in 0..count {
                            if i % 3 == 0 {
                                liveness.mark_register_live(i);
                            }
                        }
                        // Build two trees from the same data.
                        rt::local!(builder = StateValuesCache::construct(jsgraph));
                        let node1 = builder.get_node_for_values(
                            if inputs.size() == 0 { Ptr::null() } else { inputs.front_mut() },
                            inputs.size(),
                            liveness,
                        );
                        let node2 = builder.get_node_for_values(
                            if inputs.size() == 0 { Ptr::null() } else { inputs.front_mut() },
                            inputs.size(),
                            liveness,
                        );
                        // The trees should be equal since the data was the same.
                        expect_eq_5!(
                            node1.p(),
                            node2.p(),
                            c"node1",
                            c"node2",
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc",
                            230
                        );
                    }
                    count_done = true;
                }
            }
        }
    }
}

pub static STATE_VALUES_ITERATOR_TEST_BUILD_TREE_WITH_LIVENESS_IDENTICAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_state_values_iterator_test_build_tree_with_liveness_identical_test_test_info() {
    *STATE_VALUES_ITERATOR_TEST_BUILD_TREE_WITH_LIVENESS_IDENTICAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StateValuesIteratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"BuildTreeWithLivenessIdentical".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 199)).0), get_type_id_state_values_iterator_test(), SuiteApiResolver::<StateValuesIteratorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(), 199), SuiteApiResolver::<StateValuesIteratorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/state-values-utils-unittest.cc".p(), 199), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStateValuesIteratorTestBuildTreeWithLivenessIdenticalTest>(TestFactoryImpl::<StateValuesIteratorTestBuildTreeWithLivenessIdenticalTest>::new_state_values_iterator_test_build_tree_with_liveness_identical_test())).0).release().cast())
    };
}

impl StateValuesIteratorTestBuildTreeWithLivenessIdenticalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StateValuesIteratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STATE_VALUES_ITERATOR_TEST_BUILD_TREE_WITH_LIVENESS_IDENTICAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StateValuesIteratorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTestBuildTreeWithLivenessIdenticalTestVtable {
    pub destroy: unsafe fn(*mut StateValuesIteratorTestBuildTreeWithLivenessIdenticalTest),
    pub delete: unsafe fn(*mut StateValuesIteratorTestBuildTreeWithLivenessIdenticalTest),
    pub set_up: unsafe fn(*mut StateValuesIteratorTestBuildTreeWithLivenessIdenticalTest),
    pub tear_down: unsafe fn(*mut StateValuesIteratorTestBuildTreeWithLivenessIdenticalTest),
    pub test_body: unsafe fn(*mut StateValuesIteratorTestBuildTreeWithLivenessIdenticalTest),
    pub setup:
        unsafe fn(*mut StateValuesIteratorTestBuildTreeWithLivenessIdenticalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATE_VALUES_ITERATOR_TEST_BUILD_TREE_WITH_LIVENESS_IDENTICAL_TEST_VTABLE: rt::Const<(
    rt::VTable<StateValuesIteratorTestBuildTreeWithLivenessIdenticalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StateValuesIteratorTestBuildTreeWithLivenessIdenticalTestVtable {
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
