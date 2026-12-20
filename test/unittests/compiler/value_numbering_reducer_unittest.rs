// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/value-numbering-reducer-unittest.cc

use crate::lib::memory::{
    UniquePtrValueNumberingReducerTestAllInputsAreCheckedTest,
    UniquePtrValueNumberingReducerTestDeadNodesAreNeverReturnedTest,
    UniquePtrValueNumberingReducerTestOnlyEliminatableNodesAreReducedTest,
    UniquePtrValueNumberingReducerTestOperatorEqualityNotIdentityTest,
    UniquePtrValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTest,
    UniquePtrValueNumberingReducerTestWontReplaceNodeWithItselfTest, allocator, make_unique,
};
use crate::lib::ostream::basic_ostream;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::flags::Flags;
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::{Operator, OperatorProperty, PrintVerbosity};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::value_numbering_reducer::ValueNumberingReducer;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_value_numbering_reducer_test;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixinVtable, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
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
pub struct TestOperator {
    pub base: Operator,
}

impl TestOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        opcode: u16,
        properties: Flags<OperatorProperty, u8>,
        value_in: usize,
        value_out: usize,
    ) {
        Operator::construct(
            this as *mut Operator,
            opcode,
            properties,
            c"TestOp".as_ptr(),
            value_in,
            0,
            0,
            value_out,
            0,
            0,
        );
        (*this).base.vptr = &raw const TEST_OPERATOR_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestOperatorVtable {
    pub destroy: unsafe fn(*mut TestOperator),
    pub delete: unsafe fn(*mut TestOperator),
    pub equals: unsafe fn(*const TestOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const TestOperator) -> usize,
    pub print_to_impl: unsafe fn(*const TestOperator, *mut basic_ostream, i32),
}

pub static TEST_OPERATOR_VTABLE: rt::Const<(rt::VTable<TestOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestOperatorVtable {
        destroy: TestOperator::destroy,
        delete: |p0| unsafe {
            TestOperator::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TestOperator>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::print_verbosity(p2))
        },
    },
},));

pub static OP0: rt::Late<TestOperator> = rt::Late::zeroed();

pub unsafe fn start_op0() {
    TestOperator::construct(
        OP0.start(),
        0,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Idempotent),
        0,
        1,
    );
}

pub static OP1: rt::Late<TestOperator> = rt::Late::zeroed();

pub unsafe fn start_op1() {
    TestOperator::construct(
        OP1.start(),
        1,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Idempotent),
        1,
        1,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
    pub graph: TFGraph,
    pub reducer: ValueNumberingReducer,
}

impl ValueNumberingReducerTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const VALUE_NUMBERING_REDUCER_TEST_VTABLE.0.0.slots as *const rt::Table;
        ValueNumberingReducer::destroy(&raw mut (*this).reducer);
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const VALUE_NUMBERING_REDUCER_TEST_VTABLE.0.0.slots as *const rt::Table;
        TFGraph::construct(
            &raw mut (*this).graph,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ValueNumberingReducer::construct(
            &raw mut (*this).reducer,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            TFGraph::zone(Self::graph(this)),
        );
    }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        ValueNumberingReducer::reduce(&raw mut (*this).reducer, node)
    }

    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut TFGraph { &raw mut (*this).graph }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTestVtable {
    pub destroy: unsafe fn(*mut ValueNumberingReducerTest),
    pub delete: unsafe fn(*mut ValueNumberingReducerTest),
    pub set_up: unsafe fn(*mut ValueNumberingReducerTest),
    pub tear_down: unsafe fn(*mut ValueNumberingReducerTest),
    pub test_body: unsafe fn(*mut ValueNumberingReducerTest),
    pub setup: unsafe fn(*mut ValueNumberingReducerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VALUE_NUMBERING_REDUCER_TEST_VTABLE: rt::Const<(rt::VTable<ValueNumberingReducerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ValueNumberingReducerTestVtable {
            destroy: ValueNumberingReducerTest::destroy,
            delete: |p0| unsafe {
                ValueNumberingReducerTest::destroy(p0);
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
pub struct ValueNumberingReducerTestAllInputsAreCheckedTest {
    pub base: ValueNumberingReducerTest,
}

impl ValueNumberingReducerTestAllInputsAreCheckedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let na = TFGraph::new_node_2(
            ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
            OP0.p() as *const Operator,
        );
        let nb = TFGraph::new_node_2(
            ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
            OP0.p() as *const Operator,
        );
        let n1 = TFGraph::new_node_operator_node(
            ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
            OP1.p() as *const Operator,
            na,
        );
        let n2 = TFGraph::new_node_operator_node(
            ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
            OP1.p() as *const Operator,
            nb,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        ValueNumberingReducerTest::reduce(this as *mut ValueNumberingReducerTest, n1).changed()
                    ),
                    expected_result: false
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
                            __data: c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        52,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Reduce(n1).Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        ValueNumberingReducerTest::reduce(this as *mut ValueNumberingReducerTest, n2).changed()
                    ),
                    expected_result: false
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
                            __data: c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        53,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Reduce(n2).Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrValueNumberingReducerTestAllInputsAreCheckedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ValueNumberingReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllInputsAreChecked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    47,
                );
                t_2.live()
            },
            get_type_id_value_numbering_reducer_test(),
            SuiteApiResolver::<ValueNumberingReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                47,
            ),
            SuiteApiResolver::<ValueNumberingReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                47,
            ),
            UniquePtrValueNumberingReducerTestAllInputsAreCheckedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ValueNumberingReducerTestAllInputsAreCheckedTest>>(TestFactoryImplVtable::<ValueNumberingReducerTestAllInputsAreCheckedTest>::new_value_numbering_reducer_test_all_inputs_are_checked_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ValueNumberingReducerTestAllInputsAreCheckedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ValueNumberingReducerTest::construct(this as *mut ValueNumberingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const VALUE_NUMBERING_REDUCER_TEST_ALL_INPUTS_ARE_CHECKED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ValueNumberingReducerTest::destroy(this as *mut ValueNumberingReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTestAllInputsAreCheckedTestVtable {
    pub destroy: unsafe fn(*mut ValueNumberingReducerTestAllInputsAreCheckedTest),
    pub delete: unsafe fn(*mut ValueNumberingReducerTestAllInputsAreCheckedTest),
    pub set_up: unsafe fn(*mut ValueNumberingReducerTestAllInputsAreCheckedTest),
    pub tear_down: unsafe fn(*mut ValueNumberingReducerTestAllInputsAreCheckedTest),
    pub test_body: unsafe fn(*mut ValueNumberingReducerTestAllInputsAreCheckedTest),
    pub setup: unsafe fn(*mut ValueNumberingReducerTestAllInputsAreCheckedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VALUE_NUMBERING_REDUCER_TEST_ALL_INPUTS_ARE_CHECKED_TEST_VTABLE: rt::Const<(
    rt::VTable<ValueNumberingReducerTestAllInputsAreCheckedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ValueNumberingReducerTestAllInputsAreCheckedTestVtable {
        destroy: ValueNumberingReducerTestAllInputsAreCheckedTest::destroy,
        delete: |p0| unsafe {
            ValueNumberingReducerTestAllInputsAreCheckedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ValueNumberingReducerTestAllInputsAreCheckedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTestDeadNodesAreNeverReturnedTest {
    pub base: ValueNumberingReducerTest,
}

impl ValueNumberingReducerTestDeadNodesAreNeverReturnedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let n0 = TFGraph::new_node_2(
            ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
            OP0.p() as *const Operator,
        );
        let n1 = TFGraph::new_node_operator_node(
            ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
            OP1.p() as *const Operator,
            n0,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        ValueNumberingReducerTest::reduce(this as *mut ValueNumberingReducerTest, n1).changed()
                    ),
                    expected_result: false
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
                            __data: c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        60,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Reduce(n1).Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Node::kill(n1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        ValueNumberingReducerTest::reduce(
                            this as *mut ValueNumberingReducerTest,
                            TFGraph::new_node_operator_node(
                                ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
                                OP1.p() as *const Operator,
                                n0
                            )
                        )
                        .changed()
                    ),
                    expected_result: false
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
                            __data: c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        62,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Reduce(graph()->NewNode(&kOp1, n0)).Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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

pub static VALUE_NUMBERING_REDUCER_TEST_DEAD_NODES_ARE_NEVER_RETURNED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_value_numbering_reducer_test_dead_nodes_are_never_returned_test_test_info() {
    *VALUE_NUMBERING_REDUCER_TEST_DEAD_NODES_ARE_NEVER_RETURNED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrValueNumberingReducerTestDeadNodesAreNeverReturnedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ValueNumberingReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeadNodesAreNeverReturned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    57,
                );
                t_2.live()
            },
            get_type_id_value_numbering_reducer_test(),
            SuiteApiResolver::<ValueNumberingReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                57,
            ),
            SuiteApiResolver::<ValueNumberingReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                57,
            ),
            UniquePtrValueNumberingReducerTestDeadNodesAreNeverReturnedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ValueNumberingReducerTestDeadNodesAreNeverReturnedTest>>(TestFactoryImplVtable::<ValueNumberingReducerTestDeadNodesAreNeverReturnedTest>::new_value_numbering_reducer_test_dead_nodes_are_never_returned_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ValueNumberingReducerTestDeadNodesAreNeverReturnedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ValueNumberingReducerTest::construct(this as *mut ValueNumberingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const VALUE_NUMBERING_REDUCER_TEST_DEAD_NODES_ARE_NEVER_RETURNED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ValueNumberingReducerTest::destroy(this as *mut ValueNumberingReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTestDeadNodesAreNeverReturnedTestVtable {
    pub destroy: unsafe fn(*mut ValueNumberingReducerTestDeadNodesAreNeverReturnedTest),
    pub delete: unsafe fn(*mut ValueNumberingReducerTestDeadNodesAreNeverReturnedTest),
    pub set_up: unsafe fn(*mut ValueNumberingReducerTestDeadNodesAreNeverReturnedTest),
    pub tear_down: unsafe fn(*mut ValueNumberingReducerTestDeadNodesAreNeverReturnedTest),
    pub test_body: unsafe fn(*mut ValueNumberingReducerTestDeadNodesAreNeverReturnedTest),
    pub setup:
        unsafe fn(*mut ValueNumberingReducerTestDeadNodesAreNeverReturnedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VALUE_NUMBERING_REDUCER_TEST_DEAD_NODES_ARE_NEVER_RETURNED_TEST_VTABLE: rt::Const<(
    rt::VTable<ValueNumberingReducerTestDeadNodesAreNeverReturnedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ValueNumberingReducerTestDeadNodesAreNeverReturnedTestVtable {
        destroy: ValueNumberingReducerTestDeadNodesAreNeverReturnedTest::destroy,
        delete: |p0| unsafe {
            ValueNumberingReducerTestDeadNodesAreNeverReturnedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ValueNumberingReducerTestDeadNodesAreNeverReturnedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTestOnlyEliminatableNodesAreReducedTest {
    pub base: ValueNumberingReducerTest,
}

impl ValueNumberingReducerTestOnlyEliminatableNodesAreReducedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            op = TestOperator::construct(
                0,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                0,
                1
            )
        );
        let n0 = TFGraph::new_node_2(
            ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
            op as *const Operator,
        );
        let n1 = TFGraph::new_node_2(
            ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
            op as *const Operator,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        ValueNumberingReducerTest::reduce(this as *mut ValueNumberingReducerTest, n0).changed()
                    ),
                    expected_result: false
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
                            __data: c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        70,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Reduce(n0).Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        ValueNumberingReducerTest::reduce(this as *mut ValueNumberingReducerTest, n1).changed()
                    ),
                    expected_result: false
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
                            __data: c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        71,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Reduce(n1).Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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

pub static VALUE_NUMBERING_REDUCER_TEST_ONLY_ELIMINATABLE_NODES_ARE_REDUCED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_value_numbering_reducer_test_only_eliminatable_nodes_are_reduced_test_test_info() {
    *VALUE_NUMBERING_REDUCER_TEST_ONLY_ELIMINATABLE_NODES_ARE_REDUCED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrValueNumberingReducerTestOnlyEliminatableNodesAreReducedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ValueNumberingReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OnlyEliminatableNodesAreReduced".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    66,
                );
                t_2.live()
            },
            get_type_id_value_numbering_reducer_test(),
            SuiteApiResolver::<ValueNumberingReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolver::<ValueNumberingReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                66,
            ),
            UniquePtrValueNumberingReducerTestOnlyEliminatableNodesAreReducedTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<ValueNumberingReducerTestOnlyEliminatableNodesAreReducedTest>,
                >(TestFactoryImplVtable::<
                    ValueNumberingReducerTestOnlyEliminatableNodesAreReducedTest,
                >::new_value_numbering_reducer_test_only_eliminatable_nodes_are_reduced_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ValueNumberingReducerTestOnlyEliminatableNodesAreReducedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ValueNumberingReducerTest::construct(this as *mut ValueNumberingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const VALUE_NUMBERING_REDUCER_TEST_ONLY_ELIMINATABLE_NODES_ARE_REDUCED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ValueNumberingReducerTest::destroy(this as *mut ValueNumberingReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTestOnlyEliminatableNodesAreReducedTestVtable {
    pub destroy: unsafe fn(*mut ValueNumberingReducerTestOnlyEliminatableNodesAreReducedTest),
    pub delete: unsafe fn(*mut ValueNumberingReducerTestOnlyEliminatableNodesAreReducedTest),
    pub set_up: unsafe fn(*mut ValueNumberingReducerTestOnlyEliminatableNodesAreReducedTest),
    pub tear_down: unsafe fn(*mut ValueNumberingReducerTestOnlyEliminatableNodesAreReducedTest),
    pub test_body: unsafe fn(*mut ValueNumberingReducerTestOnlyEliminatableNodesAreReducedTest),
    pub setup: unsafe fn(
        *mut ValueNumberingReducerTestOnlyEliminatableNodesAreReducedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VALUE_NUMBERING_REDUCER_TEST_ONLY_ELIMINATABLE_NODES_ARE_REDUCED_TEST_VTABLE: rt::Const<(
    rt::VTable<ValueNumberingReducerTestOnlyEliminatableNodesAreReducedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ValueNumberingReducerTestOnlyEliminatableNodesAreReducedTestVtable {
        destroy: ValueNumberingReducerTestOnlyEliminatableNodesAreReducedTest::destroy,
        delete: |p0| unsafe {
            ValueNumberingReducerTestOnlyEliminatableNodesAreReducedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ValueNumberingReducerTestOnlyEliminatableNodesAreReducedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTestOperatorEqualityNotIdentityTest {
    pub base: ValueNumberingReducerTest,
}

impl ValueNumberingReducerTestOperatorEqualityNotIdentityTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(inputs, [*mut Node; MAX_INPUT_COUNT]);
        let mut i: usize = 0;
        while i < rt::len(inputs) {
            let opcode = (MAX_INPUT_COUNT + i) as u16;
            *(inputs as *mut *mut Node).add(i) = TFGraph::new_node_2(
                ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
                Zone::make_test_operator(
                    WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                    ),
                    opcode,
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Idempotent),
                    0,
                    1,
                ) as *const Operator,
            );
            i += 1;
        }
        let mut input_count_i: usize = 0;
        while input_count_i <= rt::len(inputs) {
            let mut input_count_done = false;
            while !input_count_done {
                let input_count = input_count_i;
                while !input_count_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                                83,
                                Message::shl::<usize>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<12>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"input_count\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    input_count,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !input_count_done {
                            {
                                rt::local!(
                                    op1 = TestOperator::construct(
                                        input_count as u16,
                                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                                            OperatorProperty::Idempotent
                                        ),
                                        input_count,
                                        1
                                    )
                                );
                                let n1 = TFGraph::new_node_with_input_count(
                                    ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
                                    op1 as *const Operator,
                                    input_count as i32,
                                    inputs as *const *mut Node,
                                    false,
                                );
                                let r1 = ValueNumberingReducerTest::reduce(this as *mut ValueNumberingReducerTest, n1);
                                {
                                    rt::scoped!(
                                        AssertionResultExpectation,
                                        gtest_are_ = AssertionResultExpectation {
                                            assertion_result: AssertionResult::from_bool(r1.changed()),
                                            expected_result: false
                                        }
                                    );
                                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                        {
                                            rt::temp!(t, Message);
                                            rt::temp!(t_2, basic_string<i8>);
                                            rt::temp!(t_3, AssertHelper);
                                            Message::construct(t.p());
                                            let a = t.live() as *const Message;
                                            AssertHelper::construct_string_view(t_3.p(), TestPartResultType::NonFatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(), __size: 65, _of: std::marker::PhantomData }, 88, <basic_string<i8>>::to_string_view({
                                                get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                                t_2.live()
                                            }));
                                            AssertHelper::assign(t_3.live(), a);
                                        }
                                    }
                                }
                                rt::local!(
                                    op2 = TestOperator::construct(
                                        input_count as u16,
                                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                                            OperatorProperty::Idempotent
                                        ),
                                        input_count,
                                        1
                                    )
                                );
                                let n2 = TFGraph::new_node_with_input_count(
                                    ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
                                    op2 as *const Operator,
                                    input_count as i32,
                                    inputs as *const *mut Node,
                                    false,
                                );
                                let r2 = ValueNumberingReducerTest::reduce(this as *mut ValueNumberingReducerTest, n2);
                                {
                                    rt::scoped!(
                                        AssertionResultExpectation,
                                        gtest_are_ = AssertionResultExpectation {
                                            assertion_result: AssertionResult::from_bool(r2.changed()),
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
                                            AssertHelper::construct_string_view(t_3.p(), TestPartResultType::NonFatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(), __size: 65, _of: std::marker::PhantomData }, 94, <basic_string<i8>>::to_string_view({
                                                get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                t_2.live()
                                            }));
                                            AssertHelper::assign(t_3.live(), a);
                                        }
                                    }
                                }
                                {
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    EqHelper::compare::<*mut Node, *mut Node>(
                                        &raw mut gtest_ar,
                                        c"n1".as_ptr(),
                                        c"r2.replacement()".as_ptr(),
                                        &raw const n1,
                                        &r2.replacement(),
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
                                                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc"
                                                    .as_ptr(),
                                                95,
                                                AssertionResult::failure_message(&raw const gtest_ar),
                                            );
                                            AssertHelper::assign(t_2.live(), a);
                                        }
                                    }
                                }
                            }
                            input_count_done = true;
                        }
                    }
                }
            }
            input_count_i += 1;
        }
    }
}

pub static VALUE_NUMBERING_REDUCER_TEST_OPERATOR_EQUALITY_NOT_IDENTITY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_value_numbering_reducer_test_operator_equality_not_identity_test_test_info() {
    *VALUE_NUMBERING_REDUCER_TEST_OPERATOR_EQUALITY_NOT_IDENTITY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrValueNumberingReducerTestOperatorEqualityNotIdentityTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ValueNumberingReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OperatorEqualityNotIdentity".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    75,
                );
                t_2.live()
            },
            get_type_id_value_numbering_reducer_test(),
            SuiteApiResolver::<ValueNumberingReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                75,
            ),
            SuiteApiResolver::<ValueNumberingReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                75,
            ),
            UniquePtrValueNumberingReducerTestOperatorEqualityNotIdentityTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ValueNumberingReducerTestOperatorEqualityNotIdentityTest>>(TestFactoryImplVtable::<ValueNumberingReducerTestOperatorEqualityNotIdentityTest>::new_value_numbering_reducer_test_operator_equality_not_identity_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const MAX_INPUT_COUNT: usize = 16;

impl ValueNumberingReducerTestOperatorEqualityNotIdentityTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ValueNumberingReducerTest::construct(this as *mut ValueNumberingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const VALUE_NUMBERING_REDUCER_TEST_OPERATOR_EQUALITY_NOT_IDENTITY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ValueNumberingReducerTest::destroy(this as *mut ValueNumberingReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTestOperatorEqualityNotIdentityTestVtable {
    pub destroy: unsafe fn(*mut ValueNumberingReducerTestOperatorEqualityNotIdentityTest),
    pub delete: unsafe fn(*mut ValueNumberingReducerTestOperatorEqualityNotIdentityTest),
    pub set_up: unsafe fn(*mut ValueNumberingReducerTestOperatorEqualityNotIdentityTest),
    pub tear_down: unsafe fn(*mut ValueNumberingReducerTestOperatorEqualityNotIdentityTest),
    pub test_body: unsafe fn(*mut ValueNumberingReducerTestOperatorEqualityNotIdentityTest),
    pub setup:
        unsafe fn(*mut ValueNumberingReducerTestOperatorEqualityNotIdentityTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VALUE_NUMBERING_REDUCER_TEST_OPERATOR_EQUALITY_NOT_IDENTITY_TEST_VTABLE: rt::Const<(
    rt::VTable<ValueNumberingReducerTestOperatorEqualityNotIdentityTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ValueNumberingReducerTestOperatorEqualityNotIdentityTestVtable {
        destroy: ValueNumberingReducerTestOperatorEqualityNotIdentityTest::destroy,
        delete: |p0| unsafe {
            ValueNumberingReducerTestOperatorEqualityNotIdentityTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ValueNumberingReducerTestOperatorEqualityNotIdentityTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTest {
    pub base: ValueNumberingReducerTest,
}

impl ValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(inputs, [*mut Node; TEST_BODY_MAX_INPUT_COUNT]);
        let mut i: usize = 0;
        while i < rt::len(inputs) {
            let opcode = (2 + i) as u16;
            *(inputs as *mut *mut Node).add(i) = TFGraph::new_node_2(
                ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
                Zone::make_test_operator(
                    WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                    ),
                    opcode,
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Idempotent),
                    0,
                    1,
                ) as *const Operator,
            );
            i += 1;
        }
        let mut input_count_i: usize = 0;
        while input_count_i <= rt::len(inputs) {
            let mut input_count_done = false;
            while !input_count_done {
                let input_count = input_count_i;
                while !input_count_done {
                    {
                        rt::local!(gtest_trace, ScopedTrace);
                        {
                            rt::temp!(t, Message);
                            ScopedTrace::construct_message(
                                gtest_trace,
                                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                                108,
                                Message::shl::<usize>(
                                    Message::shl_i8_array::<4>(
                                        Message::shl_i8_array::<12>(
                                            {
                                                Message::construct(t.p());
                                                t.live()
                                            },
                                            rt::literal(b"input_count\0"),
                                        ),
                                        rt::literal(b" = \0"),
                                    ),
                                    input_count,
                                ),
                            );
                        }
                        let _gtest_trace = rt::guard(gtest_trace);
                        while !input_count_done {
                            {
                                rt::local!(
                                    op1 = TestOperator::construct(
                                        1,
                                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                                            OperatorProperty::Idempotent
                                        ),
                                        input_count,
                                        1
                                    )
                                );
                                let n = TFGraph::new_node_with_input_count(
                                    ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
                                    op1 as *const Operator,
                                    input_count as i32,
                                    inputs as *const *mut Node,
                                    false,
                                );
                                let mut r =
                                    ValueNumberingReducerTest::reduce(this as *mut ValueNumberingReducerTest, n);
                                {
                                    rt::scoped!(
                                        AssertionResultExpectation,
                                        gtest_are_ = AssertionResultExpectation {
                                            assertion_result: AssertionResult::from_bool(r.changed()),
                                            expected_result: false
                                        }
                                    );
                                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                        {
                                            rt::temp!(t, Message);
                                            rt::temp!(t_2, basic_string<i8>);
                                            rt::temp!(t_3, AssertHelper);
                                            Message::construct(t.p());
                                            let a = t.live() as *const Message;
                                            AssertHelper::construct_string_view(t_3.p(), TestPartResultType::NonFatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(), __size: 65, _of: std::marker::PhantomData }, 112, <basic_string<i8>>::to_string_view({
                                                get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r.Changed()".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                                t_2.live()
                                            }));
                                            AssertHelper::assign(t_3.live(), a);
                                        }
                                    }
                                }
                                r = ValueNumberingReducerTest::reduce(
                                    this as *mut ValueNumberingReducerTest,
                                    TFGraph::new_node_with_input_count(
                                        ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
                                        op1 as *const Operator,
                                        input_count as i32,
                                        inputs as *const *mut Node,
                                        false,
                                    ),
                                );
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
                                            AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(), __size: 65, _of: std::marker::PhantomData }, 115, <basic_string<i8>>::to_string_view({
                                                get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                t_2.live()
                                            }));
                                            AssertHelper::assign(t_3.live(), a);
                                        }
                                        return;
                                    }
                                }
                                {
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    EqHelper::compare::<*mut Node, *mut Node>(
                                        &raw mut gtest_ar,
                                        c"n".as_ptr(),
                                        c"r.replacement()".as_ptr(),
                                        &raw const n,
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
                                                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc"
                                                    .as_ptr(),
                                                116,
                                                AssertionResult::failure_message(&raw const gtest_ar),
                                            );
                                            AssertHelper::assign(t_2.live(), a);
                                        }
                                    }
                                }
                                r = ValueNumberingReducerTest::reduce(
                                    this as *mut ValueNumberingReducerTest,
                                    TFGraph::new_node_with_input_count(
                                        ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
                                        op1 as *const Operator,
                                        input_count as i32,
                                        inputs as *const *mut Node,
                                        false,
                                    ),
                                );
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
                                            AssertHelper::construct_string_view(t_3.p(), TestPartResultType::FatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(), __size: 65, _of: std::marker::PhantomData }, 119, <basic_string<i8>>::to_string_view({
                                                get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"r.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                t_2.live()
                                            }));
                                            AssertHelper::assign(t_3.live(), a);
                                        }
                                        return;
                                    }
                                }
                                {
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    EqHelper::compare::<*mut Node, *mut Node>(
                                        &raw mut gtest_ar,
                                        c"n".as_ptr(),
                                        c"r.replacement()".as_ptr(),
                                        &raw const n,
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
                                                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc"
                                                    .as_ptr(),
                                                120,
                                                AssertionResult::failure_message(&raw const gtest_ar),
                                            );
                                            AssertHelper::assign(t_2.live(), a);
                                        }
                                    }
                                }
                            }
                            input_count_done = true;
                        }
                    }
                }
            }
            input_count_i += 1;
        }
    }
}

pub static VALUE_NUMBERING_REDUCER_TEST_SUBSEQUENT_REDUCTIONS_YIELD_THE_SAME_NODE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_value_numbering_reducer_test_subsequent_reductions_yield_the_same_node_test_test_info() {
    *VALUE_NUMBERING_REDUCER_TEST_SUBSEQUENT_REDUCTIONS_YIELD_THE_SAME_NODE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ValueNumberingReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SubsequentReductionsYieldTheSameNode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    100,
                );
                t_2.live()
            },
            get_type_id_value_numbering_reducer_test(),
            SuiteApiResolver::<ValueNumberingReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                100,
            ),
            SuiteApiResolver::<ValueNumberingReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                100,
            ),
            UniquePtrValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTest>>(TestFactoryImplVtable::<ValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTest>::new_value_numbering_reducer_test_subsequent_reductions_yield_the_same_node_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const TEST_BODY_MAX_INPUT_COUNT: usize = 16;

impl ValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ValueNumberingReducerTest::construct(this as *mut ValueNumberingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const VALUE_NUMBERING_REDUCER_TEST_SUBSEQUENT_REDUCTIONS_YIELD_THE_SAME_NODE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ValueNumberingReducerTest::destroy(this as *mut ValueNumberingReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTestVtable {
    pub destroy: unsafe fn(*mut ValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTest),
    pub delete: unsafe fn(*mut ValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTest),
    pub set_up: unsafe fn(*mut ValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTest),
    pub tear_down: unsafe fn(*mut ValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTest),
    pub test_body: unsafe fn(*mut ValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTest),
    pub setup: unsafe fn(
        *mut ValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VALUE_NUMBERING_REDUCER_TEST_SUBSEQUENT_REDUCTIONS_YIELD_THE_SAME_NODE_TEST_VTABLE: rt::Const<(
    rt::VTable<ValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTestVtable {
        destroy: ValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTest::destroy,
        delete: |p0| unsafe {
            ValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTestWontReplaceNodeWithItselfTest {
    pub base: ValueNumberingReducerTest,
}

impl ValueNumberingReducerTestWontReplaceNodeWithItselfTest {
    pub unsafe fn test_body(this: *mut Self) {
        let n = TFGraph::new_node_2(
            ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
            OP0.p() as *const Operator,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        ValueNumberingReducerTest::reduce(this as *mut ValueNumberingReducerTest, n).changed()
                    ),
                    expected_result: false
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
                            __data: c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        127,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Reduce(n).Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        ValueNumberingReducerTest::reduce(this as *mut ValueNumberingReducerTest, n).changed()
                    ),
                    expected_result: false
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
                            __data: c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        128,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Reduce(n).Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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

pub static VALUE_NUMBERING_REDUCER_TEST_WONT_REPLACE_NODE_WITH_ITSELF_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_value_numbering_reducer_test_wont_replace_node_with_itself_test_test_info() {
    *VALUE_NUMBERING_REDUCER_TEST_WONT_REPLACE_NODE_WITH_ITSELF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrValueNumberingReducerTestWontReplaceNodeWithItselfTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ValueNumberingReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WontReplaceNodeWithItself".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    125,
                );
                t_2.live()
            },
            get_type_id_value_numbering_reducer_test(),
            SuiteApiResolver::<ValueNumberingReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                125,
            ),
            SuiteApiResolver::<ValueNumberingReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                125,
            ),
            UniquePtrValueNumberingReducerTestWontReplaceNodeWithItselfTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ValueNumberingReducerTestWontReplaceNodeWithItselfTest>>(TestFactoryImplVtable::<ValueNumberingReducerTestWontReplaceNodeWithItselfTest>::new_value_numbering_reducer_test_wont_replace_node_with_itself_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ValueNumberingReducerTestWontReplaceNodeWithItselfTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ValueNumberingReducerTest::construct(this as *mut ValueNumberingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const VALUE_NUMBERING_REDUCER_TEST_WONT_REPLACE_NODE_WITH_ITSELF_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ValueNumberingReducerTest::destroy(this as *mut ValueNumberingReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTestWontReplaceNodeWithItselfTestVtable {
    pub destroy: unsafe fn(*mut ValueNumberingReducerTestWontReplaceNodeWithItselfTest),
    pub delete: unsafe fn(*mut ValueNumberingReducerTestWontReplaceNodeWithItselfTest),
    pub set_up: unsafe fn(*mut ValueNumberingReducerTestWontReplaceNodeWithItselfTest),
    pub tear_down: unsafe fn(*mut ValueNumberingReducerTestWontReplaceNodeWithItselfTest),
    pub test_body: unsafe fn(*mut ValueNumberingReducerTestWontReplaceNodeWithItselfTest),
    pub setup:
        unsafe fn(*mut ValueNumberingReducerTestWontReplaceNodeWithItselfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VALUE_NUMBERING_REDUCER_TEST_WONT_REPLACE_NODE_WITH_ITSELF_TEST_VTABLE: rt::Const<(
    rt::VTable<ValueNumberingReducerTestWontReplaceNodeWithItselfTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ValueNumberingReducerTestWontReplaceNodeWithItselfTestVtable {
        destroy: ValueNumberingReducerTestWontReplaceNodeWithItselfTest::destroy,
        delete: |p0| unsafe {
            ValueNumberingReducerTestWontReplaceNodeWithItselfTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ValueNumberingReducerTestWontReplaceNodeWithItselfTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
