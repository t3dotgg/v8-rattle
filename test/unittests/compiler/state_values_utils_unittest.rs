// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/state-values-utils-unittest.cc

use crate::lib::memory::{
    UniquePtrStateValuesIteratorTestBuildTreeIdenticalTest,
    UniquePtrStateValuesIteratorTestBuildTreeWithLivenessIdenticalTest,
    UniquePtrStateValuesIteratorTestEmptyIterationTest, UniquePtrStateValuesIteratorTestNestedIterationTest,
    UniquePtrStateValuesIteratorTestSimpleIterationTest, UniquePtrStateValuesIteratorTestTreeFromVectorTest,
    UniquePtrStateValuesIteratorTestTreeFromVectorWithLivenessTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::bytecode_liveness_map::BytecodeLivenessState;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, SparseInputMask};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::state_values_utils::{StateValuesAccess, StateValuesAccessIterator, StateValuesCache};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::is_int32_constant;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_state_values_iterator_test;
use crate::test_::unittests::test_utils::{WithInternalIsolateMixinTestWithContext, WithZoneMixin};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MatcherCastImplNodePtrMatcherNode, PredicateFormatterFromMatcher, make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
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
pub struct StateValuesIteratorTest {
    pub base: GraphTest,
}

impl StateValuesIteratorTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphTest::destroy(this as *mut GraphTest); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTest::construct(this as *mut GraphTest, 3);
        *(this as *mut *const rt::Table) = &raw const STATE_VALUES_ITERATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn state_values_from_vector(this: *mut Self, nodes: *mut ZoneVector<*mut Node>) -> *mut Node {
        let count = ZoneVector::<*mut Node>::size(nodes) as i32;
        TFGraph::new_node_with_input_count(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::state_values(
                GraphTest::common(this as *mut GraphTest),
                count,
                SparseInputMask::dense(),
            ),
            count,
            if count == 0 { std::ptr::null_mut::<*mut Node>() } else { ZoneVector::<*mut Node>::front(nodes) },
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
        type_info: std::ptr::null(),
        slots: StateValuesIteratorTestVtable {
            destroy: StateValuesIteratorTest::destroy,
            delete: |p0| unsafe {
                StateValuesIteratorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTestSimpleIterationTest {
    pub base: StateValuesIteratorTest,
}

impl StateValuesIteratorTestSimpleIterationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut inputs = ZoneVector::<*mut Node>::new(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        ));
        let count: i32 = 10;
        for i in 0..count {
            ZoneVector::<*mut Node>::push_back_move(
                &raw mut inputs,
                &mut GraphTest::int32_constant(this as *mut GraphTest, i),
            );
        }
        let state_values =
            StateValuesIteratorTest::state_values_from_vector(this as *mut StateValuesIteratorTest, &raw mut inputs);
        let mut i: i32 = 0;
        let range = StateValuesAccess::new(state_values);
        let mut begin = range.begin();
        let end = range.end();
        while StateValuesAccessIterator::ne(&raw const begin, &raw const end) {
            let node = StateValuesAccessIterator::deref(&raw mut begin);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, Matcher<i32>);
                    rt::temp!(t_2, Matcher<*mut Node>);
                    rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                    make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                        is_int32_constant(t_2.p(), {
                            <Matcher<i32>>::construct_from_value(t.p(), i);
                            t.live()
                        });
                        t_2.live()
                    });
                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                        *mut Node,
                        *mut Node,
                        0,
                        MatcherCastImplNodePtrMatcherNode,
                    >(&raw mut gtest_ar, t_3.live(), c"node.node".as_ptr(), &raw const node.node);
                }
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
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            39,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i = i.wrapping_add(1);
            StateValuesAccessIterator::inc(&raw mut begin);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"count".as_ptr(),
                c"i".as_ptr(),
                &raw const count,
                &raw const i,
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
                        c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                        42,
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
        rt::temp!(t_4, UniquePtrStateValuesIteratorTestSimpleIterationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StateValuesIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleIteration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    30,
                );
                t_2.live()
            },
            get_type_id_state_values_iterator_test(),
            SuiteApiResolver::<StateValuesIteratorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                30,
            ),
            SuiteApiResolver::<StateValuesIteratorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                30,
            ),
            UniquePtrStateValuesIteratorTestSimpleIterationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StateValuesIteratorTestSimpleIterationTest>>(TestFactoryImplVtable::<StateValuesIteratorTestSimpleIterationTest>::new_state_values_iterator_test_simple_iteration_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StateValuesIteratorTestSimpleIterationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StateValuesIteratorTest::construct(this as *mut StateValuesIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const STATE_VALUES_ITERATOR_TEST_SIMPLE_ITERATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StateValuesIteratorTest::destroy(this as *mut StateValuesIteratorTest); }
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
    type_info: std::ptr::null(),
    slots: StateValuesIteratorTestSimpleIterationTestVtable {
        destroy: StateValuesIteratorTestSimpleIterationTest::destroy,
        delete: |p0| unsafe {
            StateValuesIteratorTestSimpleIterationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StateValuesIteratorTestSimpleIterationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTestEmptyIterationTest {
    pub base: StateValuesIteratorTest,
}

impl StateValuesIteratorTestEmptyIterationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut inputs = ZoneVector::<*mut Node>::new(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        ));
        let state_values =
            StateValuesIteratorTest::state_values_from_vector(this as *mut StateValuesIteratorTest, &raw mut inputs);
        let mut empty = true;
        let range = StateValuesAccess::new(state_values);
        let mut begin = range.begin();
        let end = range.end();
        while StateValuesAccessIterator::ne(&raw const begin, &raw const end) {
            StateValuesAccessIterator::deref(&raw mut begin);
            empty = false;
            StateValuesAccessIterator::inc(&raw mut begin);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(empty),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        54,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"empty".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static STATE_VALUES_ITERATOR_TEST_EMPTY_ITERATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_state_values_iterator_test_empty_iteration_test_test_info() {
    *STATE_VALUES_ITERATOR_TEST_EMPTY_ITERATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStateValuesIteratorTestEmptyIterationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StateValuesIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EmptyIteration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    46,
                );
                t_2.live()
            },
            get_type_id_state_values_iterator_test(),
            SuiteApiResolver::<StateValuesIteratorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                46,
            ),
            SuiteApiResolver::<StateValuesIteratorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                46,
            ),
            UniquePtrStateValuesIteratorTestEmptyIterationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StateValuesIteratorTestEmptyIterationTest>>(TestFactoryImplVtable::<StateValuesIteratorTestEmptyIterationTest>::new_state_values_iterator_test_empty_iteration_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StateValuesIteratorTestEmptyIterationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StateValuesIteratorTest::construct(this as *mut StateValuesIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const STATE_VALUES_ITERATOR_TEST_EMPTY_ITERATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StateValuesIteratorTest::destroy(this as *mut StateValuesIteratorTest); }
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
    type_info: std::ptr::null(),
    slots: StateValuesIteratorTestEmptyIterationTestVtable {
        destroy: StateValuesIteratorTestEmptyIterationTest::destroy,
        delete: |p0| unsafe {
            StateValuesIteratorTestEmptyIterationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StateValuesIteratorTestEmptyIterationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTestNestedIterationTest {
    pub base: StateValuesIteratorTest,
}

impl StateValuesIteratorTestNestedIterationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut inputs = ZoneVector::<*mut Node>::new(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        ));
        let mut count: i32 = 0;
        for i in 0..8i32 {
            if i == 2 {
                // Single nested in index 2.
                let mut nested_inputs =
                    ZoneVector::<*mut Node>::new(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                    ));
                for _ in 0..8i32 {
                    let v = count;
                    count = v.wrapping_add(1);
                    ZoneVector::<*mut Node>::push_back_move(
                        &raw mut nested_inputs,
                        &mut GraphTest::int32_constant(this as *mut GraphTest, v),
                    );
                }
                ZoneVector::<*mut Node>::push_back_move(
                    &raw mut inputs,
                    &mut StateValuesIteratorTest::state_values_from_vector(
                        this as *mut StateValuesIteratorTest,
                        &raw mut nested_inputs,
                    ),
                );
            } else if i == 5 {
                // Double nested at index 5.
                let mut nested_inputs =
                    ZoneVector::<*mut Node>::new(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                    ));
                for j in 0..8i32 {
                    if j == 7 {
                        let mut doubly_nested_inputs = ZoneVector::<*mut Node>::new(WithZoneMixin::<
                            WithInternalIsolateMixinTestWithContext,
                        >::zone(
                            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                        ));
                        for _ in 0..2i32 {
                            let v = count;
                            count = v.wrapping_add(1);
                            ZoneVector::<*mut Node>::push_back_move(
                                &raw mut doubly_nested_inputs,
                                &mut GraphTest::int32_constant(this as *mut GraphTest, v),
                            );
                        }
                        ZoneVector::<*mut Node>::push_back_move(
                            &raw mut nested_inputs,
                            &mut StateValuesIteratorTest::state_values_from_vector(
                                this as *mut StateValuesIteratorTest,
                                &raw mut doubly_nested_inputs,
                            ),
                        );
                    } else {
                        let v = count;
                        count = v.wrapping_add(1);
                        ZoneVector::<*mut Node>::push_back_move(
                            &raw mut nested_inputs,
                            &mut GraphTest::int32_constant(this as *mut GraphTest, v),
                        );
                    }
                }
                ZoneVector::<*mut Node>::push_back_move(
                    &raw mut inputs,
                    &mut StateValuesIteratorTest::state_values_from_vector(
                        this as *mut StateValuesIteratorTest,
                        &raw mut nested_inputs,
                    ),
                );
            } else {
                let v = count;
                count = v.wrapping_add(1);
                ZoneVector::<*mut Node>::push_back_move(
                    &raw mut inputs,
                    &mut GraphTest::int32_constant(this as *mut GraphTest, v),
                );
            }
        }
        let state_values =
            StateValuesIteratorTest::state_values_from_vector(this as *mut StateValuesIteratorTest, &raw mut inputs);
        let mut i: i32 = 0;
        let range = StateValuesAccess::new(state_values);
        let mut begin = range.begin();
        let end = range.end();
        while StateValuesAccessIterator::ne(&raw const begin, &raw const end) {
            let node = StateValuesAccessIterator::deref(&raw mut begin);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, Matcher<i32>);
                    rt::temp!(t_2, Matcher<*mut Node>);
                    rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                    make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                        is_int32_constant(t_2.p(), {
                            <Matcher<i32>>::construct_from_value(t.p(), i);
                            t.live()
                        });
                        t_2.live()
                    });
                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                        *mut Node,
                        *mut Node,
                        0,
                        MatcherCastImplNodePtrMatcherNode,
                    >(&raw mut gtest_ar, t_3.live(), c"node.node".as_ptr(), &raw const node.node);
                }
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
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            91,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i = i.wrapping_add(1);
            StateValuesAccessIterator::inc(&raw mut begin);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"count".as_ptr(),
                c"i".as_ptr(),
                &raw const count,
                &raw const i,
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
                        c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static STATE_VALUES_ITERATOR_TEST_NESTED_ITERATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_state_values_iterator_test_nested_iteration_test_test_info() {
    *STATE_VALUES_ITERATOR_TEST_NESTED_ITERATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStateValuesIteratorTestNestedIterationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StateValuesIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NestedIteration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    58,
                );
                t_2.live()
            },
            get_type_id_state_values_iterator_test(),
            SuiteApiResolver::<StateValuesIteratorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                58,
            ),
            SuiteApiResolver::<StateValuesIteratorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                58,
            ),
            UniquePtrStateValuesIteratorTestNestedIterationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StateValuesIteratorTestNestedIterationTest>>(TestFactoryImplVtable::<StateValuesIteratorTestNestedIterationTest>::new_state_values_iterator_test_nested_iteration_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StateValuesIteratorTestNestedIterationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StateValuesIteratorTest::construct(this as *mut StateValuesIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const STATE_VALUES_ITERATOR_TEST_NESTED_ITERATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StateValuesIteratorTest::destroy(this as *mut StateValuesIteratorTest); }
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
    type_info: std::ptr::null(),
    slots: StateValuesIteratorTestNestedIterationTestVtable {
        destroy: StateValuesIteratorTestNestedIterationTest::destroy,
        delete: |p0| unsafe {
            StateValuesIteratorTestNestedIterationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StateValuesIteratorTestNestedIterationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTestTreeFromVectorTest {
    pub base: StateValuesIteratorTest,
}

impl StateValuesIteratorTestTreeFromVectorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let sizes: [i32; 6] = [0, 1, 2, 100, 5000, 30000];
        for count in rt::values_in(&raw const sizes) {
            let mut count_done = false;
            while !count_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            100,
                            Message::shl::<i32>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<6>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"count\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                count,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !count_done {
                        {
                            rt::local!(
                                javascript = JSOperatorBuilder::construct(WithZoneMixin::<
                                    WithInternalIsolateMixinTestWithContext,
                                >::zone(
                                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                                ))
                            );
                            rt::local!(
                                machine = MachineOperatorBuilder::construct(
                                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                                    ),
                                    MachineType::PointerRepresentation(),
                                    MachineOperatorBuilder::NO_FLAGS,
                                    AlignmentRequirements::full_unaligned_access_support()
                                )
                            );
                            rt::object!(
                                jsgraph = JSGraph::construct(
                                    WithInternalIsolateMixinTestWithContext::isolate(
                                        this as *const WithInternalIsolateMixinTestWithContext
                                    ),
                                    GraphTest::graph(this as *mut GraphTest),
                                    GraphTest::common(this as *mut GraphTest),
                                    javascript,
                                    std::ptr::null_mut::<SimplifiedOperatorBuilder>(),
                                    machine
                                )
                            );
                            // Generate the input vector.
                            let mut inputs = ZoneVector::<*mut Node>::new(WithZoneMixin::<
                                WithInternalIsolateMixinTestWithContext,
                            >::zone(
                                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                            ));
                            for i in 0..count {
                                ZoneVector::<*mut Node>::push_back_move(
                                    &raw mut inputs,
                                    &mut GraphTest::int32_constant(this as *mut GraphTest, i),
                                );
                            }
                            // Build the tree.
                            rt::local!(builder = StateValuesCache::construct(jsgraph));
                            let values_node = StateValuesCache::get_node_for_values(
                                builder,
                                if ZoneVector::<*mut Node>::size(&raw const inputs) == 0 {
                                    std::ptr::null_mut::<*mut Node>()
                                } else {
                                    ZoneVector::<*mut Node>::front(&raw mut inputs)
                                },
                                ZoneVector::<*mut Node>::size(&raw const inputs),
                                std::ptr::null::<BytecodeLivenessState>(),
                            );
                            // Check the tree contents with vector.
                            let mut i: i32 = 0;
                            let range = StateValuesAccess::new(values_node);
                            let mut begin = range.begin();
                            let end = range.end();
                            while StateValuesAccessIterator::ne(&raw const begin, &raw const end) {
                                let node = StateValuesAccessIterator::deref(&raw mut begin);
                                {
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    {
                                        rt::temp!(t, Matcher<i32>);
                                        rt::temp!(t_3, Matcher<*mut Node>);
                                        rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                        make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                                            is_int32_constant(t_3.p(), {
                                                <Matcher<i32>>::construct_from_value(t.p(), i);
                                                t.live()
                                            });
                                            t_3.live()
                                        });
                                        PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                            *mut Node,
                                            *mut Node,
                                            0,
                                            MatcherCastImplNodePtrMatcherNode,
                                        >(
                                            &raw mut gtest_ar, t_2.live(), c"node.node".as_ptr(), &raw const node.node
                                        );
                                    }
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
                                                c"../../test/unittests/compiler/state-values-utils-unittest.cc"
                                                    .as_ptr(),
                                                121,
                                                AssertionResult::failure_message(&raw const gtest_ar),
                                            );
                                            AssertHelper::assign(t_2.live(), a);
                                        }
                                    }
                                }
                                i = i.wrapping_add(1);
                                StateValuesAccessIterator::inc(&raw mut begin);
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare::<usize, usize>(
                                    &raw mut gtest_ar,
                                    c"inputs.size()".as_ptr(),
                                    c"static_cast<size_t>(i)".as_ptr(),
                                    &ZoneVector::<*mut Node>::size(&raw const inputs),
                                    &(i as usize),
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
                                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                                            124,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                        }
                        count_done = true;
                    }
                }
            }
        }
    }
}

pub static STATE_VALUES_ITERATOR_TEST_TREE_FROM_VECTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_state_values_iterator_test_tree_from_vector_test_test_info() {
    *STATE_VALUES_ITERATOR_TEST_TREE_FROM_VECTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStateValuesIteratorTestTreeFromVectorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StateValuesIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TreeFromVector".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    98,
                );
                t_2.live()
            },
            get_type_id_state_values_iterator_test(),
            SuiteApiResolver::<StateValuesIteratorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                98,
            ),
            SuiteApiResolver::<StateValuesIteratorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                98,
            ),
            UniquePtrStateValuesIteratorTestTreeFromVectorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StateValuesIteratorTestTreeFromVectorTest>>(TestFactoryImplVtable::<StateValuesIteratorTestTreeFromVectorTest>::new_state_values_iterator_test_tree_from_vector_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StateValuesIteratorTestTreeFromVectorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StateValuesIteratorTest::construct(this as *mut StateValuesIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const STATE_VALUES_ITERATOR_TEST_TREE_FROM_VECTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StateValuesIteratorTest::destroy(this as *mut StateValuesIteratorTest); }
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
    type_info: std::ptr::null(),
    slots: StateValuesIteratorTestTreeFromVectorTestVtable {
        destroy: StateValuesIteratorTestTreeFromVectorTest::destroy,
        delete: |p0| unsafe {
            StateValuesIteratorTestTreeFromVectorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StateValuesIteratorTestTreeFromVectorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTestTreeFromVectorWithLivenessTest {
    pub base: StateValuesIteratorTest,
}

impl StateValuesIteratorTestTreeFromVectorWithLivenessTest {
    pub unsafe fn test_body(this: *mut Self) {
        let sizes: [i32; 6] = [0, 1, 2, 100, 5000, 30000];
        for count in rt::values_in(&raw const sizes) {
            let mut count_done = false;
            while !count_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            130,
                            Message::shl::<i32>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<6>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"count\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                count,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !count_done {
                        {
                            rt::local!(
                                javascript = JSOperatorBuilder::construct(WithZoneMixin::<
                                    WithInternalIsolateMixinTestWithContext,
                                >::zone(
                                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                                ))
                            );
                            rt::local!(
                                machine = MachineOperatorBuilder::construct(
                                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                                    ),
                                    MachineType::PointerRepresentation(),
                                    MachineOperatorBuilder::NO_FLAGS,
                                    AlignmentRequirements::full_unaligned_access_support()
                                )
                            );
                            rt::object!(
                                jsgraph = JSGraph::construct(
                                    WithInternalIsolateMixinTestWithContext::isolate(
                                        this as *const WithInternalIsolateMixinTestWithContext
                                    ),
                                    GraphTest::graph(this as *mut GraphTest),
                                    GraphTest::common(this as *mut GraphTest),
                                    javascript,
                                    std::ptr::null_mut::<SimplifiedOperatorBuilder>(),
                                    machine
                                )
                            );
                            // Generate the input vector.
                            let mut inputs = ZoneVector::<*mut Node>::new(WithZoneMixin::<
                                WithInternalIsolateMixinTestWithContext,
                            >::zone(
                                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                            ));
                            for i in 0..count {
                                ZoneVector::<*mut Node>::push_back_move(
                                    &raw mut inputs,
                                    &mut GraphTest::int32_constant(this as *mut GraphTest, i),
                                );
                            }
                            // Generate the input liveness.
                            rt::local!(
                                liveness = BytecodeLivenessState::construct(
                                    count,
                                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                                    )
                                )
                            );
                            for i in 0..count {
                                if i % 3 == 0 {
                                    BytecodeLivenessState::mark_register_live(liveness, i);
                                }
                            }
                            // Build the tree.
                            rt::local!(builder = StateValuesCache::construct(jsgraph));
                            let values_node = StateValuesCache::get_node_for_values(
                                builder,
                                if ZoneVector::<*mut Node>::size(&raw const inputs) == 0 {
                                    std::ptr::null_mut::<*mut Node>()
                                } else {
                                    ZoneVector::<*mut Node>::front(&raw mut inputs)
                                },
                                ZoneVector::<*mut Node>::size(&raw const inputs),
                                liveness,
                            );
                            // Check the tree contents with vector.
                            let mut i: i32 = 0;
                            let mut it = StateValuesAccess::new(values_node).begin();
                            while !StateValuesAccessIterator::done(&raw const it) {
                                if BytecodeLivenessState::register_is_live(liveness, i) {
                                    {
                                        let mut gtest_ar = rt::room!(AssertionResult);
                                        {
                                            rt::temp!(t, Matcher<i32>);
                                            rt::temp!(t_3, Matcher<*mut Node>);
                                            rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                            make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                                                is_int32_constant(t_3.p(), {
                                                    <Matcher<i32>>::construct_from_value(t.p(), i);
                                                    t.live()
                                                });
                                                t_3.live()
                                            });
                                            PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                *mut Node,
                                                *mut Node,
                                                0,
                                                MatcherCastImplNodePtrMatcherNode,
                                            >(
                                                &raw mut gtest_ar,
                                                t_2.live(),
                                                c"it.node()".as_ptr(),
                                                &StateValuesAccessIterator::node(&raw mut it),
                                            );
                                        }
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
                                                    c"../../test/unittests/compiler/state-values-utils-unittest.cc"
                                                        .as_ptr(),
                                                    161,
                                                    AssertionResult::failure_message(&raw const gtest_ar),
                                                );
                                                AssertHelper::assign(t_2.live(), a);
                                            }
                                        }
                                    }
                                } else {
                                    {
                                        let mut gtest_ar = rt::room!(AssertionResult);
                                        EqHelper::compare_ptr_mutrtcvoid::<Node>(
                                            &raw mut gtest_ar,
                                            c"it.node()".as_ptr(),
                                            c"nullptr".as_ptr(),
                                            &StateValuesAccessIterator::node(&raw mut it),
                                            &std::ptr::null_mut::<rt::c_void>(),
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
                                                    c"../../test/unittests/compiler/state-values-utils-unittest.cc"
                                                        .as_ptr(),
                                                    163,
                                                    AssertionResult::failure_message(&raw const gtest_ar),
                                                );
                                                AssertHelper::assign(t_2.live(), a);
                                            }
                                        }
                                    }
                                }
                                i = i.wrapping_add(1);
                                StateValuesAccessIterator::inc(&raw mut it);
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare::<usize, usize>(
                                    &raw mut gtest_ar,
                                    c"inputs.size()".as_ptr(),
                                    c"static_cast<size_t>(i)".as_ptr(),
                                    &ZoneVector::<*mut Node>::size(&raw const inputs),
                                    &(i as usize),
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
                                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                                            167,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                        }
                        count_done = true;
                    }
                }
            }
        }
    }
}

pub static STATE_VALUES_ITERATOR_TEST_TREE_FROM_VECTOR_WITH_LIVENESS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_state_values_iterator_test_tree_from_vector_with_liveness_test_test_info() {
    *STATE_VALUES_ITERATOR_TEST_TREE_FROM_VECTOR_WITH_LIVENESS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStateValuesIteratorTestTreeFromVectorWithLivenessTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StateValuesIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TreeFromVectorWithLiveness".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    128,
                );
                t_2.live()
            },
            get_type_id_state_values_iterator_test(),
            SuiteApiResolver::<StateValuesIteratorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                128,
            ),
            SuiteApiResolver::<StateValuesIteratorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                128,
            ),
            UniquePtrStateValuesIteratorTestTreeFromVectorWithLivenessTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StateValuesIteratorTestTreeFromVectorWithLivenessTest>>(TestFactoryImplVtable::<StateValuesIteratorTestTreeFromVectorWithLivenessTest>::new_state_values_iterator_test_tree_from_vector_with_liveness_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StateValuesIteratorTestTreeFromVectorWithLivenessTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StateValuesIteratorTest::construct(this as *mut StateValuesIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const STATE_VALUES_ITERATOR_TEST_TREE_FROM_VECTOR_WITH_LIVENESS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StateValuesIteratorTest::destroy(this as *mut StateValuesIteratorTest); }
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
    type_info: std::ptr::null(),
    slots: StateValuesIteratorTestTreeFromVectorWithLivenessTestVtable {
        destroy: StateValuesIteratorTestTreeFromVectorWithLivenessTest::destroy,
        delete: |p0| unsafe {
            StateValuesIteratorTestTreeFromVectorWithLivenessTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StateValuesIteratorTestTreeFromVectorWithLivenessTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTestBuildTreeIdenticalTest {
    pub base: StateValuesIteratorTest,
}

impl StateValuesIteratorTestBuildTreeIdenticalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let sizes: [i32; 6] = [0, 1, 2, 100, 5000, 30000];
        for count in rt::values_in(&raw const sizes) {
            let mut count_done = false;
            while !count_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            173,
                            Message::shl::<i32>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<6>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"count\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                count,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !count_done {
                        {
                            rt::local!(
                                javascript = JSOperatorBuilder::construct(WithZoneMixin::<
                                    WithInternalIsolateMixinTestWithContext,
                                >::zone(
                                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                                ))
                            );
                            rt::local!(
                                machine = MachineOperatorBuilder::construct(
                                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                                    ),
                                    MachineType::PointerRepresentation(),
                                    MachineOperatorBuilder::NO_FLAGS,
                                    AlignmentRequirements::full_unaligned_access_support()
                                )
                            );
                            rt::object!(
                                jsgraph = JSGraph::construct(
                                    WithInternalIsolateMixinTestWithContext::isolate(
                                        this as *const WithInternalIsolateMixinTestWithContext
                                    ),
                                    GraphTest::graph(this as *mut GraphTest),
                                    GraphTest::common(this as *mut GraphTest),
                                    javascript,
                                    std::ptr::null_mut::<SimplifiedOperatorBuilder>(),
                                    machine
                                )
                            );
                            // Generate the input vector.
                            let mut inputs = ZoneVector::<*mut Node>::new(WithZoneMixin::<
                                WithInternalIsolateMixinTestWithContext,
                            >::zone(
                                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                            ));
                            for i in 0..count {
                                ZoneVector::<*mut Node>::push_back_move(
                                    &raw mut inputs,
                                    &mut GraphTest::int32_constant(this as *mut GraphTest, i),
                                );
                            }
                            // Build two trees from the same data.
                            rt::local!(builder = StateValuesCache::construct(jsgraph));
                            let node1 = StateValuesCache::get_node_for_values(
                                builder,
                                if ZoneVector::<*mut Node>::size(&raw const inputs) == 0 {
                                    std::ptr::null_mut::<*mut Node>()
                                } else {
                                    ZoneVector::<*mut Node>::front(&raw mut inputs)
                                },
                                ZoneVector::<*mut Node>::size(&raw const inputs),
                                std::ptr::null::<BytecodeLivenessState>(),
                            );
                            let node2 = StateValuesCache::get_node_for_values(
                                builder,
                                if ZoneVector::<*mut Node>::size(&raw const inputs) == 0 {
                                    std::ptr::null_mut::<*mut Node>()
                                } else {
                                    ZoneVector::<*mut Node>::front(&raw mut inputs)
                                },
                                ZoneVector::<*mut Node>::size(&raw const inputs),
                                std::ptr::null::<BytecodeLivenessState>(),
                            );
                            // The trees should be equal since the data was the same.
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare::<*mut Node, *mut Node>(
                                    &raw mut gtest_ar,
                                    c"node1".as_ptr(),
                                    c"node2".as_ptr(),
                                    &raw const node1,
                                    &raw const node2,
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
                                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                                            195,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                        }
                        count_done = true;
                    }
                }
            }
        }
    }
}

pub static STATE_VALUES_ITERATOR_TEST_BUILD_TREE_IDENTICAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_state_values_iterator_test_build_tree_identical_test_test_info() {
    *STATE_VALUES_ITERATOR_TEST_BUILD_TREE_IDENTICAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStateValuesIteratorTestBuildTreeIdenticalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StateValuesIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BuildTreeIdentical".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    171,
                );
                t_2.live()
            },
            get_type_id_state_values_iterator_test(),
            SuiteApiResolver::<StateValuesIteratorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                171,
            ),
            SuiteApiResolver::<StateValuesIteratorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                171,
            ),
            UniquePtrStateValuesIteratorTestBuildTreeIdenticalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StateValuesIteratorTestBuildTreeIdenticalTest>>(TestFactoryImplVtable::<StateValuesIteratorTestBuildTreeIdenticalTest>::new_state_values_iterator_test_build_tree_identical_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StateValuesIteratorTestBuildTreeIdenticalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StateValuesIteratorTest::construct(this as *mut StateValuesIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const STATE_VALUES_ITERATOR_TEST_BUILD_TREE_IDENTICAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StateValuesIteratorTest::destroy(this as *mut StateValuesIteratorTest); }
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
    type_info: std::ptr::null(),
    slots: StateValuesIteratorTestBuildTreeIdenticalTestVtable {
        destroy: StateValuesIteratorTestBuildTreeIdenticalTest::destroy,
        delete: |p0| unsafe {
            StateValuesIteratorTestBuildTreeIdenticalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StateValuesIteratorTestBuildTreeIdenticalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTestBuildTreeWithLivenessIdenticalTest {
    pub base: StateValuesIteratorTest,
}

impl StateValuesIteratorTestBuildTreeWithLivenessIdenticalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let sizes: [i32; 6] = [0, 1, 2, 100, 5000, 30000];
        for count in rt::values_in(&raw const sizes) {
            let mut count_done = false;
            while !count_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            201,
                            Message::shl::<i32>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<6>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"count\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                count,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !count_done {
                        {
                            rt::local!(
                                javascript = JSOperatorBuilder::construct(WithZoneMixin::<
                                    WithInternalIsolateMixinTestWithContext,
                                >::zone(
                                    this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                                ))
                            );
                            rt::local!(
                                machine = MachineOperatorBuilder::construct(
                                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                                    ),
                                    MachineType::PointerRepresentation(),
                                    MachineOperatorBuilder::NO_FLAGS,
                                    AlignmentRequirements::full_unaligned_access_support()
                                )
                            );
                            rt::object!(
                                jsgraph = JSGraph::construct(
                                    WithInternalIsolateMixinTestWithContext::isolate(
                                        this as *const WithInternalIsolateMixinTestWithContext
                                    ),
                                    GraphTest::graph(this as *mut GraphTest),
                                    GraphTest::common(this as *mut GraphTest),
                                    javascript,
                                    std::ptr::null_mut::<SimplifiedOperatorBuilder>(),
                                    machine
                                )
                            );
                            // Generate the input vector.
                            let mut inputs = ZoneVector::<*mut Node>::new(WithZoneMixin::<
                                WithInternalIsolateMixinTestWithContext,
                            >::zone(
                                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                            ));
                            for i in 0..count {
                                ZoneVector::<*mut Node>::push_back_move(
                                    &raw mut inputs,
                                    &mut GraphTest::int32_constant(this as *mut GraphTest, i),
                                );
                            }
                            // Generate the input liveness.
                            rt::local!(
                                liveness = BytecodeLivenessState::construct(
                                    count,
                                    WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                                    )
                                )
                            );
                            for i in 0..count {
                                if i % 3 == 0 {
                                    BytecodeLivenessState::mark_register_live(liveness, i);
                                }
                            }
                            // Build two trees from the same data.
                            rt::local!(builder = StateValuesCache::construct(jsgraph));
                            let node1 = StateValuesCache::get_node_for_values(
                                builder,
                                if ZoneVector::<*mut Node>::size(&raw const inputs) == 0 {
                                    std::ptr::null_mut::<*mut Node>()
                                } else {
                                    ZoneVector::<*mut Node>::front(&raw mut inputs)
                                },
                                ZoneVector::<*mut Node>::size(&raw const inputs),
                                liveness,
                            );
                            let node2 = StateValuesCache::get_node_for_values(
                                builder,
                                if ZoneVector::<*mut Node>::size(&raw const inputs) == 0 {
                                    std::ptr::null_mut::<*mut Node>()
                                } else {
                                    ZoneVector::<*mut Node>::front(&raw mut inputs)
                                },
                                ZoneVector::<*mut Node>::size(&raw const inputs),
                                liveness,
                            );
                            // The trees should be equal since the data was the same.
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare::<*mut Node, *mut Node>(
                                    &raw mut gtest_ar,
                                    c"node1".as_ptr(),
                                    c"node2".as_ptr(),
                                    &raw const node1,
                                    &raw const node2,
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
                                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                                            230,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                        }
                        count_done = true;
                    }
                }
            }
        }
    }
}

pub static STATE_VALUES_ITERATOR_TEST_BUILD_TREE_WITH_LIVENESS_IDENTICAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_state_values_iterator_test_build_tree_with_liveness_identical_test_test_info() {
    *STATE_VALUES_ITERATOR_TEST_BUILD_TREE_WITH_LIVENESS_IDENTICAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStateValuesIteratorTestBuildTreeWithLivenessIdenticalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StateValuesIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BuildTreeWithLivenessIdentical".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    199,
                );
                t_2.live()
            },
            get_type_id_state_values_iterator_test(),
            SuiteApiResolver::<StateValuesIteratorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                199,
            ),
            SuiteApiResolver::<StateValuesIteratorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                199,
            ),
            UniquePtrStateValuesIteratorTestBuildTreeWithLivenessIdenticalTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<StateValuesIteratorTestBuildTreeWithLivenessIdenticalTest>,
                >(TestFactoryImplVtable::<
                    StateValuesIteratorTestBuildTreeWithLivenessIdenticalTest,
                >::new_state_values_iterator_test_build_tree_with_liveness_identical_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StateValuesIteratorTestBuildTreeWithLivenessIdenticalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StateValuesIteratorTest::construct(this as *mut StateValuesIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const STATE_VALUES_ITERATOR_TEST_BUILD_TREE_WITH_LIVENESS_IDENTICAL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StateValuesIteratorTest::destroy(this as *mut StateValuesIteratorTest); }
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
    type_info: std::ptr::null(),
    slots: StateValuesIteratorTestBuildTreeWithLivenessIdenticalTestVtable {
        destroy: StateValuesIteratorTestBuildTreeWithLivenessIdenticalTest::destroy,
        delete: |p0| unsafe {
            StateValuesIteratorTestBuildTreeWithLivenessIdenticalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StateValuesIteratorTestBuildTreeWithLivenessIdenticalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
