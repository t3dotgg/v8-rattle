// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/node-unittest.cc

use crate::lib::memory::{
    UniquePtrNodeTestAppendAndTrimTest, UniquePtrNodeTestAppendInputTest, UniquePtrNodeTestAppendInputsAndIteratorTest,
    UniquePtrNodeTestBigNodesTest, UniquePtrNodeTestInputIteratorEmptyTest, UniquePtrNodeTestInputIteratorOneTest,
    UniquePtrNodeTestInputIteratorTwoTest, UniquePtrNodeTestInputsTest, UniquePtrNodeTestInsertInputsTest,
    UniquePtrNodeTestNewTest, UniquePtrNodeTestNewWithInputsTest, UniquePtrNodeTestNodeUseIteratorReplaceUsesSelfTest,
    UniquePtrNodeTestNodeUseIteratorReplaceUsesTest, UniquePtrNodeTestNullAllInputsTest,
    UniquePtrNodeTestNullInputsAppendedTest, UniquePtrNodeTestNullInputsSimpleTest, UniquePtrNodeTestOwnedByGraphTest,
    UniquePtrNodeTestOwnedByTest, UniquePtrNodeTestRemoveInputTest, UniquePtrNodeTestReplaceInputMultipleUsesTest,
    UniquePtrNodeTestReplaceInputTest, UniquePtrNodeTestReplaceUsesFromAppendedInputsTest,
    UniquePtrNodeTestReplaceUsesNoneTest, UniquePtrNodeTestTrimInputCountInlineTest,
    UniquePtrNodeTestTrimInputCountOutOfLine1Test, UniquePtrNodeTestTrimInputCountOutOfLine2Test,
    UniquePtrNodeTestTrimThenAppendTest, UniquePtrNodeTestUseIteratorEmptyTest, UniquePtrNodeTestUseIteratorOneTest,
    UniquePtrNodeTestUseIteratorTwoTest, UniquePtrNodeTestUsesTest, allocator, make_unique,
};
use crate::lib::set::multiset;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    TupleNodePtrNodeNode, TupleNodePtrNodeNode_2, TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_4, tuple,
};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq, check_eq_3, cmp_eq_impl_ptr_2, v8_fatal};
use crate::src::base::macros::arraysize_2;
use crate::src::compiler::node::{InputsConstIterator, Node, NodeInputs, NodeUses, UseEdgesIterator, UsesConstIterator};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::test_::unittests::copies::lib::set::eq;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ContainsMatcher, contains, elements_are_node, elements_are_node_node, elements_are_node_node_node,
    unordered_elements_are, unordered_elements_are_node,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_node_test;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixinVtable, WithZoneMixin};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAreArrayMatcher, ElementsAreMatcher, ElementsAreMatcherNode, PredicateFormatterFromMatcher,
    PredicateFormatterFromMatcherNodePtrTupleElementsAreMatcher,
    PredicateFormatterFromMatcherNodePtrTupleUnorderedElementsAreMatcher, UnorderedElementsAreMatcher,
    UnorderedElementsAreMatcherNode, elements_are, elements_are_2, elements_are_3, elements_are_array_ptr,
    make_predicate_formatter_from_matcher_2, make_predicate_formatter_from_matcher_3,
};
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
pub struct NodeTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl NodeTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const NODE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestVtable {
    pub destroy: unsafe fn(*mut NodeTest),
    pub delete: unsafe fn(*mut NodeTest),
    pub set_up: unsafe fn(*mut NodeTest),
    pub tear_down: unsafe fn(*mut NodeTest),
    pub test_body: unsafe fn(*mut NodeTest),
    pub setup: unsafe fn(*mut NodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_VTABLE: rt::Const<(rt::VTable<NodeTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeTestVtable {
        destroy: NodeTest::destroy,
        delete: |p0| unsafe {
            NodeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub const OPCODE0: IrOpcodeValue = IrOpcodeValue::Start;

pub static OPCODE0_STATIC: rt::Const<IrOpcodeValue> = rt::Const::new(OPCODE0);

pub const OPCODE1: IrOpcodeValue = IrOpcodeValue::Loop;

pub const OPCODE2: IrOpcodeValue = IrOpcodeValue::Branch;

pub const OPCODE3: IrOpcodeValue = IrOpcodeValue::Switch;

pub static OP0: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_op0() {
    Operator::construct(
        OP0.start(),
        OPCODE0 as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"Op0".as_ptr(),
        0,
        0,
        0,
        1,
        0,
        0,
    );
}

pub static OP1: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_op1() {
    Operator::construct(
        OP1.start(),
        OPCODE1 as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"Op1".as_ptr(),
        1,
        0,
        0,
        1,
        0,
        0,
    );
}

pub static OP2: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_op2() {
    Operator::construct(
        OP2.start(),
        OPCODE2 as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"Op2".as_ptr(),
        2,
        0,
        0,
        1,
        0,
        0,
    );
}

pub static OP3: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_op3() {
    Operator::construct(
        OP3.start(),
        OPCODE3 as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"Op3".as_ptr(),
        3,
        0,
        0,
        1,
        0,
        0,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestNewTest {
    pub base: NodeTest,
}

impl NodeTestNewTest {
    pub unsafe fn test_body(this: *mut Self) {
        let node = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            1,
            OP0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(&raw mut gtest_ar, c"1U".as_ptr(), c"node->id()".as_ptr(), &1, &Node::id(node));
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"node->UseCount()".as_ptr(),
                &0,
                &Node::use_count(node),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(NodeUses::empty(&Node::uses(node))),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        44,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->uses().empty()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"node->InputCount()".as_ptr(),
                &0,
                &Node::input_count(node),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Node::inputs(node).empty()),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        46,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const Operator, *const Operator>(
                &raw mut gtest_ar,
                c"&kOp0".as_ptr(),
                c"node->op()".as_ptr(),
                &OP0.p(),
                &Node::op(node),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<IrOpcodeValue, IrOpcodeValue>(
                &raw mut gtest_ar,
                c"kOpcode0".as_ptr(),
                c"node->opcode()".as_ptr(),
                OPCODE0_STATIC.p(),
                &Node::opcode(node),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        48,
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
        rt::temp!(t_4, UniquePtrNodeTestNewTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"New".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    40,
                );
                t_2.live()
            },
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                40,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                40,
            ),
            UniquePtrNodeTestNewTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestNewTest>>(TestFactoryImplVtable::<
                    NodeTestNewTest,
                >::new_node_test_new_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTestNewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) = &raw const NODE_TEST_NEW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestNewTestVtable {
    pub destroy: unsafe fn(*mut NodeTestNewTest),
    pub delete: unsafe fn(*mut NodeTestNewTest),
    pub set_up: unsafe fn(*mut NodeTestNewTest),
    pub tear_down: unsafe fn(*mut NodeTestNewTest),
    pub test_body: unsafe fn(*mut NodeTestNewTest),
    pub setup: unsafe fn(*mut NodeTestNewTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_NEW_TEST_VTABLE: rt::Const<(rt::VTable<NodeTestNewTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeTestNewTestVtable {
        destroy: NodeTestNewTest::destroy,
        delete: |p0| unsafe {
            NodeTestNewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodeTestNewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestNewWithInputsTest {
    pub base: NodeTest,
}

impl NodeTestNewWithInputsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let n0 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            0,
            OP0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"n0->UseCount()".as_ptr(),
                &0,
                &Node::use_count(n0),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"n0->InputCount()".as_ptr(),
                &0,
                &Node::input_count(n0),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let n1 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            1,
            OP1.p(),
            1,
            &raw const n0,
            false,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"n0->UseCount()".as_ptr(),
                &1,
                &Node::use_count(n0),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherNodePtrTupleUnorderedElementsAreMatcher::call::<
                NodeUses,
                UnorderedElementsAreMatcher<tuple<*mut Node>>,
                1,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<UnorderedElementsAreMatcher<tuple<*mut Node>>>(
                    unordered_elements_are(n1),
                ),
                c"n0->uses()".as_ptr(),
                &Node::uses(n0),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"n1->UseCount()".as_ptr(),
                &0,
                &Node::use_count(n1),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"n1->InputCount()".as_ptr(),
                &1,
                &Node::input_count(n1),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        60,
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
                c"n0".as_ptr(),
                c"n1->InputAt(0)".as_ptr(),
                &raw const n0,
                &Node::input_at(n1, 0),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut n0_n1: [*mut Node; 2] = [n0, n1];
        let n2 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            2,
            OP2.p(),
            2,
            &raw mut n0_n1 as *const *mut Node,
            false,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"n0->UseCount()".as_ptr(),
                &2,
                &Node::use_count(n0),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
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
                    unordered_elements_are_node(n1, n2),
                ),
                c"n0->uses()".as_ptr(),
                &Node::uses(n0),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherNodePtrTupleUnorderedElementsAreMatcher::call::<
                NodeUses,
                UnorderedElementsAreMatcher<tuple<*mut Node>>,
                1,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<UnorderedElementsAreMatcher<tuple<*mut Node>>>(
                    unordered_elements_are(n2),
                ),
                c"n1->uses()".as_ptr(),
                &Node::uses(n1),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"n2->InputCount()".as_ptr(),
                &2,
                &Node::input_count(n2),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        67,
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
                c"n0".as_ptr(),
                c"n2->InputAt(0)".as_ptr(),
                &raw const n0,
                &Node::input_at(n2, 0),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        68,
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
                c"n1".as_ptr(),
                c"n2->InputAt(1)".as_ptr(),
                &raw const n1,
                &Node::input_at(n2, 1),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static NODE_TEST_NEW_WITH_INPUTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_new_with_inputs_test_test_info() {
    *NODE_TEST_NEW_WITH_INPUTS_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrNodeTestNewWithInputsTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"NewWithInputs".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        52,
                    );
                    t_2.live()
                },
                get_type_id_node_test(),
                SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                    52,
                ),
                SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                    52,
                ),
                UniquePtrNodeTestNewWithInputsTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestNewWithInputsTest>>(
                        TestFactoryImplVtable::<NodeTestNewWithInputsTest>::new_node_test_new_with_inputs_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl NodeTestNewWithInputsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_TEST_NEW_WITH_INPUTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestNewWithInputsTestVtable {
    pub destroy: unsafe fn(*mut NodeTestNewWithInputsTest),
    pub delete: unsafe fn(*mut NodeTestNewWithInputsTest),
    pub set_up: unsafe fn(*mut NodeTestNewWithInputsTest),
    pub tear_down: unsafe fn(*mut NodeTestNewWithInputsTest),
    pub test_body: unsafe fn(*mut NodeTestNewWithInputsTest),
    pub setup: unsafe fn(*mut NodeTestNewWithInputsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_NEW_WITH_INPUTS_TEST_VTABLE: rt::Const<(rt::VTable<NodeTestNewWithInputsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTestNewWithInputsTestVtable {
            destroy: NodeTestNewWithInputsTest::destroy,
            delete: |p0| unsafe {
                NodeTestNewWithInputsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NodeTestNewWithInputsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestInputIteratorEmptyTest {
    pub base: NodeTest,
}

impl NodeTestInputIteratorEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let node = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            0,
            OP0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<InputsConstIterator, InputsConstIterator>(
                &raw mut gtest_ar,
                c"node->inputs().begin()".as_ptr(),
                c"node->inputs().end()".as_ptr(),
                &Node::inputs(node).begin(),
                &Node::inputs(node).end(),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static NODE_TEST_INPUT_ITERATOR_EMPTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_input_iterator_empty_test_test_info() {
    *NODE_TEST_INPUT_ITERATOR_EMPTY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeTestInputIteratorEmptyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InputIteratorEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    73,
                );
                t_2.live()
            },
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                73,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                73,
            ),
            UniquePtrNodeTestInputIteratorEmptyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestInputIteratorEmptyTest>>(
                    TestFactoryImplVtable::<NodeTestInputIteratorEmptyTest>::new_node_test_input_iterator_empty_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTestInputIteratorEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_TEST_INPUT_ITERATOR_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestInputIteratorEmptyTestVtable {
    pub destroy: unsafe fn(*mut NodeTestInputIteratorEmptyTest),
    pub delete: unsafe fn(*mut NodeTestInputIteratorEmptyTest),
    pub set_up: unsafe fn(*mut NodeTestInputIteratorEmptyTest),
    pub tear_down: unsafe fn(*mut NodeTestInputIteratorEmptyTest),
    pub test_body: unsafe fn(*mut NodeTestInputIteratorEmptyTest),
    pub setup: unsafe fn(*mut NodeTestInputIteratorEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_INPUT_ITERATOR_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<NodeTestInputIteratorEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTestInputIteratorEmptyTestVtable {
            destroy: NodeTestInputIteratorEmptyTest::destroy,
            delete: |p0| unsafe {
                NodeTestInputIteratorEmptyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NodeTestInputIteratorEmptyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestInputIteratorOneTest {
    pub base: NodeTest,
}

impl NodeTestInputIteratorOneTest {
    pub unsafe fn test_body(this: *mut Self) {
        let n0 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            0,
            OP0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n1 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            1,
            OP1.p(),
            1,
            &raw const n0,
            false,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherNodePtrTupleElementsAreMatcher::call::<
                NodeInputs,
                ElementsAreMatcher<tuple<*mut Node>>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<*mut Node>>>(elements_are_3::<
                    *mut Node,
                >(n0)),
                c"n1->inputs()".as_ptr(),
                &Node::inputs(n1),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static NODE_TEST_INPUT_ITERATOR_ONE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_input_iterator_one_test_test_info() {
    *NODE_TEST_INPUT_ITERATOR_ONE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeTestInputIteratorOneTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InputIteratorOne".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    79,
                );
                t_2.live()
            },
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                79,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                79,
            ),
            UniquePtrNodeTestInputIteratorOneTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestInputIteratorOneTest>>(
                    TestFactoryImplVtable::<NodeTestInputIteratorOneTest>::new_node_test_input_iterator_one_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTestInputIteratorOneTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_TEST_INPUT_ITERATOR_ONE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestInputIteratorOneTestVtable {
    pub destroy: unsafe fn(*mut NodeTestInputIteratorOneTest),
    pub delete: unsafe fn(*mut NodeTestInputIteratorOneTest),
    pub set_up: unsafe fn(*mut NodeTestInputIteratorOneTest),
    pub tear_down: unsafe fn(*mut NodeTestInputIteratorOneTest),
    pub test_body: unsafe fn(*mut NodeTestInputIteratorOneTest),
    pub setup: unsafe fn(*mut NodeTestInputIteratorOneTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_INPUT_ITERATOR_ONE_TEST_VTABLE: rt::Const<(rt::VTable<NodeTestInputIteratorOneTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTestInputIteratorOneTestVtable {
            destroy: NodeTestInputIteratorOneTest::destroy,
            delete: |p0| unsafe {
                NodeTestInputIteratorOneTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NodeTestInputIteratorOneTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestInputIteratorTwoTest {
    pub base: NodeTest,
}

impl NodeTestInputIteratorTwoTest {
    pub unsafe fn test_body(this: *mut Self) {
        let n0 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            0,
            OP0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n1 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            1,
            OP1.p(),
            1,
            &raw const n0,
            false,
        );
        let mut n0_n1: [*mut Node; 2] = [n0, n1];
        let n2 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            2,
            OP2.p(),
            2,
            &raw mut n0_n1 as *const *mut Node,
            false,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcherNode>::call::<NodeInputs, ElementsAreMatcherNode, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherNode>(elements_are::<*mut Node>(n0, n1)),
                c"n2->inputs()".as_ptr(),
                &Node::inputs(n2),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static NODE_TEST_INPUT_ITERATOR_TWO_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_input_iterator_two_test_test_info() {
    *NODE_TEST_INPUT_ITERATOR_TWO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeTestInputIteratorTwoTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InputIteratorTwo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    86,
                );
                t_2.live()
            },
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                86,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                86,
            ),
            UniquePtrNodeTestInputIteratorTwoTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestInputIteratorTwoTest>>(
                    TestFactoryImplVtable::<NodeTestInputIteratorTwoTest>::new_node_test_input_iterator_two_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTestInputIteratorTwoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_TEST_INPUT_ITERATOR_TWO_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestInputIteratorTwoTestVtable {
    pub destroy: unsafe fn(*mut NodeTestInputIteratorTwoTest),
    pub delete: unsafe fn(*mut NodeTestInputIteratorTwoTest),
    pub set_up: unsafe fn(*mut NodeTestInputIteratorTwoTest),
    pub tear_down: unsafe fn(*mut NodeTestInputIteratorTwoTest),
    pub test_body: unsafe fn(*mut NodeTestInputIteratorTwoTest),
    pub setup: unsafe fn(*mut NodeTestInputIteratorTwoTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_INPUT_ITERATOR_TWO_TEST_VTABLE: rt::Const<(rt::VTable<NodeTestInputIteratorTwoTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTestInputIteratorTwoTestVtable {
            destroy: NodeTestInputIteratorTwoTest::destroy,
            delete: |p0| unsafe {
                NodeTestInputIteratorTwoTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NodeTestInputIteratorTwoTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestUseIteratorEmptyTest {
    pub base: NodeTest,
}

impl NodeTestUseIteratorEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let node = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            0,
            OP0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<UsesConstIterator, UsesConstIterator>(
                &raw mut gtest_ar,
                c"node->uses().begin()".as_ptr(),
                c"node->uses().end()".as_ptr(),
                &Node::uses(node).begin(),
                &Node::uses(node).end(),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static NODE_TEST_USE_ITERATOR_EMPTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_use_iterator_empty_test_test_info() {
    *NODE_TEST_USE_ITERATOR_EMPTY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeTestUseIteratorEmptyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UseIteratorEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    95,
                );
                t_2.live()
            },
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                95,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                95,
            ),
            UniquePtrNodeTestUseIteratorEmptyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestUseIteratorEmptyTest>>(
                    TestFactoryImplVtable::<NodeTestUseIteratorEmptyTest>::new_node_test_use_iterator_empty_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTestUseIteratorEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_TEST_USE_ITERATOR_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestUseIteratorEmptyTestVtable {
    pub destroy: unsafe fn(*mut NodeTestUseIteratorEmptyTest),
    pub delete: unsafe fn(*mut NodeTestUseIteratorEmptyTest),
    pub set_up: unsafe fn(*mut NodeTestUseIteratorEmptyTest),
    pub tear_down: unsafe fn(*mut NodeTestUseIteratorEmptyTest),
    pub test_body: unsafe fn(*mut NodeTestUseIteratorEmptyTest),
    pub setup: unsafe fn(*mut NodeTestUseIteratorEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_USE_ITERATOR_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<NodeTestUseIteratorEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTestUseIteratorEmptyTestVtable {
            destroy: NodeTestUseIteratorEmptyTest::destroy,
            delete: |p0| unsafe {
                NodeTestUseIteratorEmptyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NodeTestUseIteratorEmptyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestUseIteratorOneTest {
    pub base: NodeTest,
}

impl NodeTestUseIteratorOneTest {
    pub unsafe fn test_body(this: *mut Self) {
        let n0 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            0,
            OP0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n1 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            1,
            OP1.p(),
            1,
            &raw const n0,
            false,
        );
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
                >(n1)),
                c"n0->uses()".as_ptr(),
                &Node::uses(n0),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static NODE_TEST_USE_ITERATOR_ONE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_use_iterator_one_test_test_info() {
    *NODE_TEST_USE_ITERATOR_ONE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeTestUseIteratorOneTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UseIteratorOne".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    101,
                );
                t_2.live()
            },
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                101,
            ),
            UniquePtrNodeTestUseIteratorOneTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestUseIteratorOneTest>>(
                    TestFactoryImplVtable::<NodeTestUseIteratorOneTest>::new_node_test_use_iterator_one_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTestUseIteratorOneTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_TEST_USE_ITERATOR_ONE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestUseIteratorOneTestVtable {
    pub destroy: unsafe fn(*mut NodeTestUseIteratorOneTest),
    pub delete: unsafe fn(*mut NodeTestUseIteratorOneTest),
    pub set_up: unsafe fn(*mut NodeTestUseIteratorOneTest),
    pub tear_down: unsafe fn(*mut NodeTestUseIteratorOneTest),
    pub test_body: unsafe fn(*mut NodeTestUseIteratorOneTest),
    pub setup: unsafe fn(*mut NodeTestUseIteratorOneTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_USE_ITERATOR_ONE_TEST_VTABLE: rt::Const<(rt::VTable<NodeTestUseIteratorOneTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTestUseIteratorOneTestVtable {
            destroy: NodeTestUseIteratorOneTest::destroy,
            delete: |p0| unsafe {
                NodeTestUseIteratorOneTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NodeTestUseIteratorOneTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestUseIteratorTwoTest {
    pub base: NodeTest,
}

impl NodeTestUseIteratorTwoTest {
    pub unsafe fn test_body(this: *mut Self) {
        let n0 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            0,
            OP0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n1 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            1,
            OP1.p(),
            1,
            &raw const n0,
            false,
        );
        let mut n0_n1: [*mut Node; 2] = [n0, n1];
        let n2 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            2,
            OP2.p(),
            2,
            &raw mut n0_n1 as *const *mut Node,
            false,
        );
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
                    unordered_elements_are_node(n1, n2),
                ),
                c"n0->uses()".as_ptr(),
                &Node::uses(n0),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static NODE_TEST_USE_ITERATOR_TWO_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_use_iterator_two_test_test_info() {
    *NODE_TEST_USE_ITERATOR_TWO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeTestUseIteratorTwoTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UseIteratorTwo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    108,
                );
                t_2.live()
            },
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                108,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                108,
            ),
            UniquePtrNodeTestUseIteratorTwoTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestUseIteratorTwoTest>>(
                    TestFactoryImplVtable::<NodeTestUseIteratorTwoTest>::new_node_test_use_iterator_two_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTestUseIteratorTwoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_TEST_USE_ITERATOR_TWO_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestUseIteratorTwoTestVtable {
    pub destroy: unsafe fn(*mut NodeTestUseIteratorTwoTest),
    pub delete: unsafe fn(*mut NodeTestUseIteratorTwoTest),
    pub set_up: unsafe fn(*mut NodeTestUseIteratorTwoTest),
    pub tear_down: unsafe fn(*mut NodeTestUseIteratorTwoTest),
    pub test_body: unsafe fn(*mut NodeTestUseIteratorTwoTest),
    pub setup: unsafe fn(*mut NodeTestUseIteratorTwoTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_USE_ITERATOR_TWO_TEST_VTABLE: rt::Const<(rt::VTable<NodeTestUseIteratorTwoTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTestUseIteratorTwoTestVtable {
            destroy: NodeTestUseIteratorTwoTest::destroy,
            delete: |p0| unsafe {
                NodeTestUseIteratorTwoTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NodeTestUseIteratorTwoTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestOwnedByTest {
    pub base: NodeTest,
}

impl NodeTestOwnedByTest {
    pub unsafe fn test_body(this: *mut Self) {
        let n0 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            0,
            OP0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Node::owned_by(n0, n0)),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        119,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n0->OwnedBy(n0)".as_ptr(),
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
        let n1 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            1,
            OP1.p(),
            1,
            &raw const n0,
            false,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Node::owned_by(n0, n0)),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        121,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n0->OwnedBy(n0)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Node::owned_by(n1, n1)),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        122,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n1->OwnedBy(n1)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Node::owned_by(n0, n1)),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        123,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n0->OwnedBy(n1)".as_ptr(),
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
        let mut n0_n1: [*mut Node; 2] = [n0, n1];
        let n2 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            2,
            OP2.p(),
            2,
            &raw mut n0_n1 as *const *mut Node,
            false,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Node::owned_by(n0, n0)),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        126,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n0->OwnedBy(n0)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Node::owned_by(n1, n1)),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        127,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n1->OwnedBy(n1)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Node::owned_by(n2, n2)),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        128,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n2->OwnedBy(n2)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Node::owned_by(n0, n1)),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        129,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n0->OwnedBy(n1)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Node::owned_by(n0, n2)),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        130,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n0->OwnedBy(n2)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Node::owned_by(n1, n2)),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        131,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n1->OwnedBy(n2)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Node::owned_by_with_owner2(n0, n1, n2)),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        132,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n0->OwnedBy(n1, n2)".as_ptr(),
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
        Node::replace_input(n2, 0, n2);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Node::owned_by(n0, n1)),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        134,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n0->OwnedBy(n1)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Node::owned_by(n1, n2)),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        135,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n1->OwnedBy(n2)".as_ptr(),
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
        Node::replace_input(n2, 1, n0);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Node::owned_by(n0, n1)),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        137,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n0->OwnedBy(n1)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Node::owned_by(n1, n2)),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        138,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n1->OwnedBy(n2)".as_ptr(),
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

pub static NODE_TEST_OWNED_BY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_owned_by_test_test_info() {
    *NODE_TEST_OWNED_BY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeTestOwnedByTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OwnedBy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    117,
                );
                t_2.live()
            },
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                117,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                117,
            ),
            UniquePtrNodeTestOwnedByTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestOwnedByTest>>(TestFactoryImplVtable::<
                    NodeTestOwnedByTest,
                >::new_node_test_owned_by_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTestOwnedByTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) = &raw const NODE_TEST_OWNED_BY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestOwnedByTestVtable {
    pub destroy: unsafe fn(*mut NodeTestOwnedByTest),
    pub delete: unsafe fn(*mut NodeTestOwnedByTest),
    pub set_up: unsafe fn(*mut NodeTestOwnedByTest),
    pub tear_down: unsafe fn(*mut NodeTestOwnedByTest),
    pub test_body: unsafe fn(*mut NodeTestOwnedByTest),
    pub setup: unsafe fn(*mut NodeTestOwnedByTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_OWNED_BY_TEST_VTABLE: rt::Const<(rt::VTable<NodeTestOwnedByTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTestOwnedByTestVtable {
            destroy: NodeTestOwnedByTest::destroy,
            delete: |p0| unsafe {
                NodeTestOwnedByTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NodeTestOwnedByTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestReplaceUsesNoneTest {
    pub base: NodeTest,
}

impl NodeTestReplaceUsesNoneTest {
    pub unsafe fn test_body(this: *mut Self) {
        let n0 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            0,
            OP0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n1 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            1,
            OP1.p(),
            1,
            &raw const n0,
            false,
        );
        let mut n0_n1: [*mut Node; 2] = [n0, n1];
        let n2 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            2,
            OP2.p(),
            2,
            &raw mut n0_n1 as *const *mut Node,
            false,
        );
        let node = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            42,
            OP0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(NodeUses::empty(&Node::uses(node))),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        148,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->uses().empty()".as_ptr(),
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
        Node::replace_uses(node, n0);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(NodeUses::empty(&Node::uses(node))),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        150,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->uses().empty()".as_ptr(),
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
        Node::replace_uses(node, n1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(NodeUses::empty(&Node::uses(node))),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        152,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->uses().empty()".as_ptr(),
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
        Node::replace_uses(node, n2);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(NodeUses::empty(&Node::uses(node))),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        154,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->uses().empty()".as_ptr(),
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

pub static NODE_TEST_REPLACE_USES_NONE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_replace_uses_none_test_test_info() {
    *NODE_TEST_REPLACE_USES_NONE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeTestReplaceUsesNoneTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReplaceUsesNone".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    142,
                );
                t_2.live()
            },
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                142,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                142,
            ),
            UniquePtrNodeTestReplaceUsesNoneTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestReplaceUsesNoneTest>>(
                    TestFactoryImplVtable::<NodeTestReplaceUsesNoneTest>::new_node_test_replace_uses_none_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTestReplaceUsesNoneTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_TEST_REPLACE_USES_NONE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestReplaceUsesNoneTestVtable {
    pub destroy: unsafe fn(*mut NodeTestReplaceUsesNoneTest),
    pub delete: unsafe fn(*mut NodeTestReplaceUsesNoneTest),
    pub set_up: unsafe fn(*mut NodeTestReplaceUsesNoneTest),
    pub tear_down: unsafe fn(*mut NodeTestReplaceUsesNoneTest),
    pub test_body: unsafe fn(*mut NodeTestReplaceUsesNoneTest),
    pub setup: unsafe fn(*mut NodeTestReplaceUsesNoneTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_REPLACE_USES_NONE_TEST_VTABLE: rt::Const<(rt::VTable<NodeTestReplaceUsesNoneTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTestReplaceUsesNoneTestVtable {
            destroy: NodeTestReplaceUsesNoneTest::destroy,
            delete: |p0| unsafe {
                NodeTestReplaceUsesNoneTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NodeTestReplaceUsesNoneTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestAppendInputTest {
    pub base: NodeTest,
}

impl NodeTestAppendInputTest {
    pub unsafe fn test_body(this: *mut Self) {
        let n0 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            0,
            OP0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n1 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            1,
            OP1.p(),
            1,
            &raw const n0,
            false,
        );
        let node = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            12345,
            OP0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            true,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Node::inputs(node).empty()),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        162,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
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
        Node::append_input(
            node,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            n0,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Node::inputs(node).empty()),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        164,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherNodePtrTupleElementsAreMatcher::call::<
                NodeInputs,
                ElementsAreMatcher<tuple<*mut Node>>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<*mut Node>>>(elements_are_3::<
                    *mut Node,
                >(n0)),
                c"node->inputs()".as_ptr(),
                &Node::inputs(node),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        165,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Node::append_input(
            node,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            n1,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcherNode>::call::<NodeInputs, ElementsAreMatcherNode, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherNode>(elements_are::<*mut Node>(n0, n1)),
                c"node->inputs()".as_ptr(),
                &Node::inputs(node),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Node::append_input(
            node,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            n0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleNodePtrNodeNode_4>>::call::<
                NodeInputs,
                ElementsAreMatcher<TupleNodePtrNodeNode_4>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleNodePtrNodeNode_4>>(
                    elements_are_node(n0, n1, n0),
                ),
                c"node->inputs()".as_ptr(),
                &Node::inputs(node),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Node::append_input(
            node,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            n0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleNodePtrNodeNode_3>>::call::<
                NodeInputs,
                ElementsAreMatcher<TupleNodePtrNodeNode_3>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleNodePtrNodeNode_3>>(
                    elements_are_node_node(n0, n1, n0, n0),
                ),
                c"node->inputs()".as_ptr(),
                &Node::inputs(node),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Node::append_input(
            node,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            n1,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleNodePtrNodeNode_2>>::call::<
                NodeInputs,
                ElementsAreMatcher<TupleNodePtrNodeNode_2>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleNodePtrNodeNode_2>>(
                    elements_are_node_node_node(n0, n1, n0, n0, n1),
                ),
                c"node->inputs()".as_ptr(),
                &Node::inputs(node),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static NODE_TEST_APPEND_INPUT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_append_input_test_test_info() {
    *NODE_TEST_APPEND_INPUT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeTestAppendInputTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AppendInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                158,
            ),
            UniquePtrNodeTestAppendInputTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<NodeTestAppendInputTest>>(TestFactoryImplVtable::<
                        NodeTestAppendInputTest,
                    >::new_node_test_append_input_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTestAppendInputTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) = &raw const NODE_TEST_APPEND_INPUT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestAppendInputTestVtable {
    pub destroy: unsafe fn(*mut NodeTestAppendInputTest),
    pub delete: unsafe fn(*mut NodeTestAppendInputTest),
    pub set_up: unsafe fn(*mut NodeTestAppendInputTest),
    pub tear_down: unsafe fn(*mut NodeTestAppendInputTest),
    pub test_body: unsafe fn(*mut NodeTestAppendInputTest),
    pub setup: unsafe fn(*mut NodeTestAppendInputTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_APPEND_INPUT_TEST_VTABLE: rt::Const<(rt::VTable<NodeTestAppendInputTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTestAppendInputTestVtable {
            destroy: NodeTestAppendInputTest::destroy,
            delete: |p0| unsafe {
                NodeTestAppendInputTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NodeTestAppendInputTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestTrimThenAppendTest {
    pub base: NodeTest,
}

impl NodeTestTrimThenAppendTest {
    pub unsafe fn test_body(this: *mut Self) {
        let n0 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            0,
            OP0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n1 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            1,
            OP0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n2 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            2,
            OP0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n3 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            3,
            OP0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n4 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            4,
            OP0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n5 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            5,
            OP0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n6 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            6,
            OP0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n7 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            7,
            OP0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n8 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            8,
            OP0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n9 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            9,
            OP0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let node = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            12345,
            OP0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            true,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Node::inputs(node).empty()),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        190,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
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
        Node::append_input(
            node,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            n0,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Node::inputs(node).empty()),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        193,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherNodePtrTupleElementsAreMatcher::call::<
                NodeInputs,
                ElementsAreMatcher<tuple<*mut Node>>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<*mut Node>>>(elements_are_3::<
                    *mut Node,
                >(n0)),
                c"node->inputs()".as_ptr(),
                &Node::inputs(node),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Node::trim_input_count(node, 0);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Node::inputs(node).empty()),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        197,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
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
        Node::append_input(
            node,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            n1,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Node::inputs(node).empty()),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        200,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherNodePtrTupleElementsAreMatcher::call::<
                NodeInputs,
                ElementsAreMatcher<tuple<*mut Node>>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<*mut Node>>>(elements_are_3::<
                    *mut Node,
                >(n1)),
                c"node->inputs()".as_ptr(),
                &Node::inputs(node),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        201,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Node::append_input(
            node,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            n2,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Node::inputs(node).empty()),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        204,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcherNode>::call::<NodeInputs, ElementsAreMatcherNode, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherNode>(elements_are::<*mut Node>(n1, n2)),
                c"node->inputs()".as_ptr(),
                &Node::inputs(node),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        205,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Node::trim_input_count(node, 1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Node::inputs(node).empty()),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        208,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherNodePtrTupleElementsAreMatcher::call::<
                NodeInputs,
                ElementsAreMatcher<tuple<*mut Node>>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<*mut Node>>>(elements_are_3::<
                    *mut Node,
                >(n1)),
                c"node->inputs()".as_ptr(),
                &Node::inputs(node),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        209,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Node::append_input(
            node,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            n3,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Node::inputs(node).empty()),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        212,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcherNode>::call::<NodeInputs, ElementsAreMatcherNode, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherNode>(elements_are::<*mut Node>(n1, n3)),
                c"node->inputs()".as_ptr(),
                &Node::inputs(node),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        213,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Node::append_input(
            node,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            n4,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Node::inputs(node).empty()),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        216,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleNodePtrNodeNode_4>>::call::<
                NodeInputs,
                ElementsAreMatcher<TupleNodePtrNodeNode_4>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleNodePtrNodeNode_4>>(
                    elements_are_node(n1, n3, n4),
                ),
                c"node->inputs()".as_ptr(),
                &Node::inputs(node),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        217,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Node::append_input(
            node,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            n5,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Node::inputs(node).empty()),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        220,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleNodePtrNodeNode_3>>::call::<
                NodeInputs,
                ElementsAreMatcher<TupleNodePtrNodeNode_3>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleNodePtrNodeNode_3>>(
                    elements_are_node_node(n1, n3, n4, n5),
                ),
                c"node->inputs()".as_ptr(),
                &Node::inputs(node),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        221,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Node::append_input(
            node,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            n6,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Node::inputs(node).empty()),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        224,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleNodePtrNodeNode_2>>::call::<
                NodeInputs,
                ElementsAreMatcher<TupleNodePtrNodeNode_2>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleNodePtrNodeNode_2>>(
                    elements_are_node_node_node(n1, n3, n4, n5, n6),
                ),
                c"node->inputs()".as_ptr(),
                &Node::inputs(node),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        225,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Node::append_input(
            node,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            n7,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Node::inputs(node).empty()),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        228,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleNodePtrNodeNode>>::call::<
                NodeInputs,
                ElementsAreMatcher<TupleNodePtrNodeNode>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleNodePtrNodeNode>>(elements_are_2::<
                    *mut Node,
                >(
                    n1, n3, n4, n5, n6, n7,
                )),
                c"node->inputs()".as_ptr(),
                &Node::inputs(node),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        229,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Node::trim_input_count(node, 4);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleNodePtrNodeNode_3>>::call::<
                NodeInputs,
                ElementsAreMatcher<TupleNodePtrNodeNode_3>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleNodePtrNodeNode_3>>(
                    elements_are_node_node(n1, n3, n4, n5),
                ),
                c"node->inputs()".as_ptr(),
                &Node::inputs(node),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        232,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Node::append_input(
            node,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            n8,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Node::inputs(node).empty()),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        235,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleNodePtrNodeNode_2>>::call::<
                NodeInputs,
                ElementsAreMatcher<TupleNodePtrNodeNode_2>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleNodePtrNodeNode_2>>(
                    elements_are_node_node_node(n1, n3, n4, n5, n8),
                ),
                c"node->inputs()".as_ptr(),
                &Node::inputs(node),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Node::append_input(
            node,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            n9,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Node::inputs(node).empty()),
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
                            __data: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        239,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleNodePtrNodeNode>>::call::<
                NodeInputs,
                ElementsAreMatcher<TupleNodePtrNodeNode>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleNodePtrNodeNode>>(elements_are_2::<
                    *mut Node,
                >(
                    n1, n3, n4, n5, n8, n9,
                )),
                c"node->inputs()".as_ptr(),
                &Node::inputs(node),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        240,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static NODE_TEST_TRIM_THEN_APPEND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_trim_then_append_test_test_info() {
    *NODE_TEST_TRIM_THEN_APPEND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeTestTrimThenAppendTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TrimThenAppend".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    177,
                );
                t_2.live()
            },
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                177,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                177,
            ),
            UniquePtrNodeTestTrimThenAppendTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestTrimThenAppendTest>>(
                    TestFactoryImplVtable::<NodeTestTrimThenAppendTest>::new_node_test_trim_then_append_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTestTrimThenAppendTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_TEST_TRIM_THEN_APPEND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestTrimThenAppendTestVtable {
    pub destroy: unsafe fn(*mut NodeTestTrimThenAppendTest),
    pub delete: unsafe fn(*mut NodeTestTrimThenAppendTest),
    pub set_up: unsafe fn(*mut NodeTestTrimThenAppendTest),
    pub tear_down: unsafe fn(*mut NodeTestTrimThenAppendTest),
    pub test_body: unsafe fn(*mut NodeTestTrimThenAppendTest),
    pub setup: unsafe fn(*mut NodeTestTrimThenAppendTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_TRIM_THEN_APPEND_TEST_VTABLE: rt::Const<(rt::VTable<NodeTestTrimThenAppendTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTestTrimThenAppendTestVtable {
            destroy: NodeTestTrimThenAppendTest::destroy,
            delete: |p0| unsafe {
                NodeTestTrimThenAppendTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NodeTestTrimThenAppendTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestBigNodesTest {
    pub base: NodeTest,
}

impl NodeTestBigNodesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(inputs, [*mut Node; MAX_SIZE as usize]);
        let n0 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            0,
            OP0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n1 = Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            1,
            OP1.p(),
            1,
            &raw const n0,
            false,
        );
        for i in 0..MAX_SIZE {
            *(inputs as *mut *mut Node).offset(i as isize) = if (i & 1) != 0 { n0 } else { n1 };
        }
        let mut size: i32 = 13;
        while size <= MAX_SIZE {
            let node = Node::make(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
                12345,
                OP0.p(),
                size,
                inputs as *const *mut Node,
                false,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"size".as_ptr(),
                    c"node->InputCount()".as_ptr(),
                    &raw const size,
                    &Node::input_count(node),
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
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            257,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            for i in 0..size {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<*mut Node, *mut Node>(
                        &raw mut gtest_ar,
                        c"inputs[i]".as_ptr(),
                        c"node->InputAt(i)".as_ptr(),
                        (inputs as *mut *mut Node).offset(i as isize),
                        &Node::input_at(node, i),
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
                                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                                260,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ContainsMatcher>::call_2::<NodeUses, false>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ContainsMatcher>(contains(node)),
                    c"n0->uses()".as_ptr(),
                    &Node::uses(n0),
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
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            263,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ContainsMatcher>::call_2::<NodeUses, false>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ContainsMatcher>(contains(node)),
                    c"n1->uses()".as_ptr(),
                    &Node::uses(n1),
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
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            264,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, ElementsAreArrayMatcher<*mut Node>);
                    rt::temp!(t_2, PredicateFormatterFromMatcher<ElementsAreArrayMatcher<*mut Node>>);
                    make_predicate_formatter_from_matcher_3::<ElementsAreArrayMatcher<*mut Node>>(t_2.p(), {
                        elements_are_array_ptr::<*mut Node>(t.p(), inputs as *const *mut Node, size as usize);
                        t.live()
                    });
                    PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<*mut Node>>::call::<
                        NodeInputs,
                        ElementsAreArrayMatcher<*mut Node>,
                        0,
                        (),
                    >(
                        &raw mut gtest_ar, t_2.live(), c"node->inputs()".as_ptr(), &Node::inputs(node)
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
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            265,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            size = size.wrapping_add(9);
        }
    }
}

pub static NODE_TEST_BIG_NODES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_big_nodes_test_test_info() {
    *NODE_TEST_BIG_NODES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeTestBigNodesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BigNodes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    244,
                );
                t_2.live()
            },
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                244,
            ),
            UniquePtrNodeTestBigNodesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestBigNodesTest>>(TestFactoryImplVtable::<
                    NodeTestBigNodesTest,
                >::new_node_test_big_nodes_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const MAX_SIZE: i32 = 512;

impl NodeTestBigNodesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) = &raw const NODE_TEST_BIG_NODES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestBigNodesTestVtable {
    pub destroy: unsafe fn(*mut NodeTestBigNodesTest),
    pub delete: unsafe fn(*mut NodeTestBigNodesTest),
    pub set_up: unsafe fn(*mut NodeTestBigNodesTest),
    pub tear_down: unsafe fn(*mut NodeTestBigNodesTest),
    pub test_body: unsafe fn(*mut NodeTestBigNodesTest),
    pub setup: unsafe fn(*mut NodeTestBigNodesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_BIG_NODES_TEST_VTABLE: rt::Const<(rt::VTable<NodeTestBigNodesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTestBigNodesTestVtable {
            destroy: NodeTestBigNodesTest::destroy,
            delete: |p0| unsafe {
                NodeTestBigNodesTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NodeTestBigNodesTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

macro_rules! check_uses {
    ($node:expr, $a:expr) => {{
        let mut array: [*mut crate::src::compiler::node::Node; 1] = [$a];
        let size: i32 = if array[0] != 1usize as *mut crate::src::compiler::node::Node {
            rt::len(&raw const array) as i32
        } else {
            0
        };
        crate::test_::unittests::compiler::node_unittest::check_use_chain(
            $node,
            &raw mut array as *mut *mut crate::src::compiler::node::Node,
            size,
        );
    }};
    ($node:expr, $a:expr, $a_2:expr) => {{
        let mut array: [*mut crate::src::compiler::node::Node; 2] = [$a, $a_2];
        let size: i32 = if array[0] != 1usize as *mut crate::src::compiler::node::Node {
            rt::len(&raw const array) as i32
        } else {
            0
        };
        crate::test_::unittests::compiler::node_unittest::check_use_chain(
            $node,
            &raw mut array as *mut *mut crate::src::compiler::node::Node,
            size,
        );
    }};
}
pub(crate) use check_uses;

macro_rules! check_uses_2 {
    ($node:expr, $a:expr) => {
        let mut array: [*mut crate::src::compiler::node::Node; 1] = [$a];
        let size: i32 = if array[0] != 1usize as *mut crate::src::compiler::node::Node {
            rt::len(&raw const array) as i32
        } else {
            0
        };
        crate::test_::unittests::compiler::node_unittest::check_use_chain(
            $node,
            &raw mut array as *mut *mut crate::src::compiler::node::Node,
            size,
        );
    };
}
pub(crate) use check_uses_2;

macro_rules! check_uses_3 {
    ($node:expr, $a:expr) => {{
        let mut array: [*mut crate::src::compiler::node::Node; 2] = [$a, $a];
        let size: i32 = if array[0] != 1usize as *mut crate::src::compiler::node::Node {
            rt::len(&raw const array) as i32
        } else {
            0
        };
        crate::test_::unittests::compiler::node_unittest::check_use_chain(
            $node,
            &raw mut array as *mut *mut crate::src::compiler::node::Node,
            size,
        );
    }};
}
pub(crate) use check_uses_3;

pub unsafe fn check_use_chain(node: *mut Node, uses: *mut *mut Node, use_count: i32) {
    // Check ownership.
    if use_count == 1 {
        check!(Node::owned_by(node, *uses.add(0)), c"node->OwnedBy(uses[0])");
    }
    if use_count > 1 {
        let first_use = *uses.add(0);
        let mut different_uses = false;
        for i in 0..use_count {
            if *uses.offset(i as isize) != first_use {
                different_uses = true;
                break;
            }
        }
        if different_uses {
            // If there are different uses, check that node is not owned by any use.
            for i in 0..use_count {
                check!(!Node::owned_by(node, *uses.offset(i as isize)), c"!node->OwnedBy(uses[i])");
            }
        } else {
            // If all uses are the same, check that node is owned by that use.
            check!(Node::owned_by(node, first_use), c"node->OwnedBy(first_use)");
        }
    }
    // Check the self-reported use count.
    check_eq!(use_count, Node::use_count(node), c"use_count == node->UseCount()");
    // Build the expectation set.
    rt::object!(multiset<*mut Node>, expect_set = <multiset<*mut Node>>::construct());
    for i in 0..use_count {
        <multiset<*mut Node>>::insert::<*mut Node>(expect_set, *uses.offset(i as isize));
    }
    {
        // Check that iterating over the uses gives the right counts.
        rt::object!(multiset<*mut Node>, use_set = <multiset<*mut Node>>::construct());
        let range = Node::uses(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            <multiset<*mut Node>>::insert::<*mut Node>(use_set, use_);
            UsesConstIterator::inc(&raw mut begin);
        }
        check!(eq(expect_set, use_set), c"expect_set == use_set");
    }
    {
        // Check that iterating over the use edges gives the right counts,
        // input indices, from(), and to() pointers.
        rt::object!(multiset<*mut Node>, use_set = <multiset<*mut Node>>::construct());
        let range = Node::use_edges(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let edge = begin.deref();
            let _cmp = cmp_eq_impl_ptr_2::<Node>(node, edge.to());
            rt::check!(_cmp, v8_fatal, c"node == edge.to()");
            let _cmp = cmp_eq_impl_ptr_2::<Node>(node, Node::input_at(edge.from(), edge.index()));
            rt::check!(_cmp, v8_fatal, c"node == edge.from()->InputAt(edge.index())");
            <multiset<*mut Node>>::insert_node(use_set, edge.from());
            UseEdgesIterator::inc(&raw mut begin);
        }
        check!(eq(expect_set, use_set), c"expect_set == use_set");
    }
    // Check the use nodes actually have the node as inputs.
    let range = Node::uses(node);
    let mut begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let use_ = begin.deref();
        let mut count: usize = 0;
        let range_2 = Node::inputs(use_);
        let mut begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while begin_2.ne(end_2) {
            let input = begin_2.deref();
            if input == node {
                count = count.wrapping_add(1);
            }
            InputsConstIterator::inc(&raw mut begin_2);
        }
        check_eq_3!(
            count,
            <multiset<*mut Node>>::count(expect_set, &raw const use_),
            c"count == expect_set.count(use)"
        );
        UsesConstIterator::inc(&raw mut begin);
    }
}

pub unsafe fn check_inputs_3(node: *mut Node, inputs: *mut *mut Node, input_count: i32) {
    check_eq!(input_count, Node::input_count(node), c"input_count == node->InputCount()");
    // Check input_at().
    for i in 0..input_count {
        let _cmp = cmp_eq_impl_ptr_2::<Node>(*inputs.offset(i as isize), Node::input_at(node, i));
        rt::check!(_cmp, v8_fatal, c"inputs[i] == node->InputAt(i)");
    }
    // Check input iterator.
    let mut index: i32 = 0;
    let range = Node::inputs(node);
    let mut begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let input = begin.deref();
        let _cmp = cmp_eq_impl_ptr_2::<Node>(*inputs.offset(index as isize), input);
        rt::check!(_cmp, v8_fatal, c"inputs[index] == input");
        index = index.wrapping_add(1);
        InputsConstIterator::inc(&raw mut begin);
    }
    // Check use lists of inputs.
    for i in 0..input_count {
        let input = *inputs.offset(i as isize);
        if input.is_null() {
            // skip null inputs
            continue;
        }
        let mut found = false;
        // Check regular use list.
        let range_2 = Node::uses(input);
        let mut begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while begin_2.ne(end_2) {
            let use_ = begin_2.deref();
            if use_ == node {
                found = true;
                break;
            }
            UsesConstIterator::inc(&raw mut begin_2);
        }
        check!(found, c"found");
        let mut count: i32 = 0;
        // Check use edge list.
        let range_3 = Node::use_edges(input);
        let mut begin_3 = range_3.begin();
        let end_3 = range_3.end();
        while begin_3.ne(end_3) {
            let edge = begin_3.deref();
            if edge.from() == node && edge.to() == input && edge.index() == i {
                count = count.wrapping_add(1);
            }
            UseEdgesIterator::inc(&raw mut begin_3);
        }
        check_eq!(1, count, c"1 == count");
    }
}

macro_rules! check_inputs {
    ($node:expr, $a:expr) => {{
        let mut array: [*mut crate::src::compiler::node::Node; 1] = [$a];
        let size: i32 = if array[0] != 1usize as *mut crate::src::compiler::node::Node {
            rt::len(&raw const array) as i32
        } else {
            0
        };
        crate::test_::unittests::compiler::node_unittest::check_inputs_3(
            $node,
            &raw mut array as *mut *mut crate::src::compiler::node::Node,
            size,
        );
    }};
    ($node:expr, $a:expr, $a_2:expr) => {{
        let mut array: [*mut crate::src::compiler::node::Node; 2] = [$a, $a_2];
        let size: i32 = if array[0] != 1usize as *mut crate::src::compiler::node::Node {
            rt::len(&raw const array) as i32
        } else {
            0
        };
        crate::test_::unittests::compiler::node_unittest::check_inputs_3(
            $node,
            &raw mut array as *mut *mut crate::src::compiler::node::Node,
            size,
        );
    }};
    ($node:expr, $a:expr, $a_2:expr, $a_3:expr, $a_4:expr) => {
        let mut array: [*mut crate::src::compiler::node::Node; 4] = [$a, $a_2, $a_3, $a_4];
        let size: i32 = if array[0] != 1usize as *mut crate::src::compiler::node::Node {
            rt::len(&raw const array) as i32
        } else {
            0
        };
        crate::test_::unittests::compiler::node_unittest::check_inputs_3(
            $node,
            &raw mut array as *mut *mut crate::src::compiler::node::Node,
            size,
        );
    };
    ($node:expr, $a:expr, $a_2:expr, $a_3:expr) => {{
        let mut array: [*mut crate::src::compiler::node::Node; 3] = [$a, $a_2, $a_3];
        let size: i32 = if array[0] != 1usize as *mut crate::src::compiler::node::Node {
            rt::len(&raw const array) as i32
        } else {
            0
        };
        crate::test_::unittests::compiler::node_unittest::check_inputs_3(
            $node,
            &raw mut array as *mut *mut crate::src::compiler::node::Node,
            size,
        );
    }};
}
pub(crate) use check_inputs;

macro_rules! check_inputs_2 {
    ($node:expr, $a:expr) => {{
        let mut array: [*mut crate::src::compiler::node::Node; 2] = [$a, $a];
        let size: i32 = if array[0] != 1usize as *mut crate::src::compiler::node::Node {
            rt::len(&raw const array) as i32
        } else {
            0
        };
        crate::test_::unittests::compiler::node_unittest::check_inputs_3(
            $node,
            &raw mut array as *mut *mut crate::src::compiler::node::Node,
            size,
        );
    }};
}
pub(crate) use check_inputs_2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestNodeUseIteratorReplaceUsesTest {
    pub base: NodeTest,
}

impl NodeTestNodeUseIteratorReplaceUsesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            graph = TFGraph::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let n0 = TFGraph::new_node_2(graph, OP0.p());
        let n1 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
        let n2 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
        let n3 = TFGraph::new_node_2(graph, OP0.p());
        check_uses!(n0, n1, n2);
        check_inputs!(n1, n0);
        check_inputs!(n2, n0);
        Node::replace_uses(n0, n3);
        check_uses!(n0, 1usize as *mut Node);
        check_uses!(n1, 1usize as *mut Node);
        check_uses!(n2, 1usize as *mut Node);
        check_uses!(n3, n1, n2);
        check_inputs!(n1, n3);
        let mut array: [*mut Node; 1] = [n3];
        let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
        check_inputs_3(n2, &raw mut array as *mut *mut Node, size);
    }
}

pub static NODE_TEST_NODE_USE_ITERATOR_REPLACE_USES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_node_use_iterator_replace_uses_test_test_info() {
    *NODE_TEST_NODE_USE_ITERATOR_REPLACE_USES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeTestNodeUseIteratorReplaceUsesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NodeUseIteratorReplaceUses".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    396,
                );
                t_2.live()
            },
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                396,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                396,
            ),
            UniquePtrNodeTestNodeUseIteratorReplaceUsesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestNodeUseIteratorReplaceUsesTest>>(TestFactoryImplVtable::<NodeTestNodeUseIteratorReplaceUsesTest>::new_node_test_node_use_iterator_replace_uses_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTestNodeUseIteratorReplaceUsesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_TEST_NODE_USE_ITERATOR_REPLACE_USES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestNodeUseIteratorReplaceUsesTestVtable {
    pub destroy: unsafe fn(*mut NodeTestNodeUseIteratorReplaceUsesTest),
    pub delete: unsafe fn(*mut NodeTestNodeUseIteratorReplaceUsesTest),
    pub set_up: unsafe fn(*mut NodeTestNodeUseIteratorReplaceUsesTest),
    pub tear_down: unsafe fn(*mut NodeTestNodeUseIteratorReplaceUsesTest),
    pub test_body: unsafe fn(*mut NodeTestNodeUseIteratorReplaceUsesTest),
    pub setup: unsafe fn(*mut NodeTestNodeUseIteratorReplaceUsesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_NODE_USE_ITERATOR_REPLACE_USES_TEST_VTABLE: rt::Const<(
    rt::VTable<NodeTestNodeUseIteratorReplaceUsesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeTestNodeUseIteratorReplaceUsesTestVtable {
        destroy: NodeTestNodeUseIteratorReplaceUsesTest::destroy,
        delete: |p0| unsafe {
            NodeTestNodeUseIteratorReplaceUsesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodeTestNodeUseIteratorReplaceUsesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestNodeUseIteratorReplaceUsesSelfTest {
    pub base: NodeTest,
}

impl NodeTestNodeUseIteratorReplaceUsesSelfTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            graph = TFGraph::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let n0 = TFGraph::new_node_2(graph, OP0.p());
        let n1 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
        check_uses!(n0, n1);
        check_uses!(n1, 1usize as *mut Node);
        Node::replace_input(n1, 0, n1); // Create self-reference.
        check_uses!(n0, 1usize as *mut Node);
        check_uses!(n1, n1);
        let n2 = TFGraph::new_node_2(graph, OP0.p());
        Node::replace_uses(n1, n2);
        check_uses!(n0, 1usize as *mut Node);
        check_uses!(n1, 1usize as *mut Node);
        check_uses_2!(n2, n1);
    }
}

pub static NODE_TEST_NODE_USE_ITERATOR_REPLACE_USES_SELF_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_node_use_iterator_replace_uses_self_test_test_info() {
    *NODE_TEST_NODE_USE_ITERATOR_REPLACE_USES_SELF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeTestNodeUseIteratorReplaceUsesSelfTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NodeUseIteratorReplaceUsesSelf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    419,
                );
                t_2.live()
            },
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                419,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                419,
            ),
            UniquePtrNodeTestNodeUseIteratorReplaceUsesSelfTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestNodeUseIteratorReplaceUsesSelfTest>>(TestFactoryImplVtable::<NodeTestNodeUseIteratorReplaceUsesSelfTest>::new_node_test_node_use_iterator_replace_uses_self_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTestNodeUseIteratorReplaceUsesSelfTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_TEST_NODE_USE_ITERATOR_REPLACE_USES_SELF_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestNodeUseIteratorReplaceUsesSelfTestVtable {
    pub destroy: unsafe fn(*mut NodeTestNodeUseIteratorReplaceUsesSelfTest),
    pub delete: unsafe fn(*mut NodeTestNodeUseIteratorReplaceUsesSelfTest),
    pub set_up: unsafe fn(*mut NodeTestNodeUseIteratorReplaceUsesSelfTest),
    pub tear_down: unsafe fn(*mut NodeTestNodeUseIteratorReplaceUsesSelfTest),
    pub test_body: unsafe fn(*mut NodeTestNodeUseIteratorReplaceUsesSelfTest),
    pub setup: unsafe fn(*mut NodeTestNodeUseIteratorReplaceUsesSelfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_NODE_USE_ITERATOR_REPLACE_USES_SELF_TEST_VTABLE: rt::Const<(
    rt::VTable<NodeTestNodeUseIteratorReplaceUsesSelfTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeTestNodeUseIteratorReplaceUsesSelfTestVtable {
        destroy: NodeTestNodeUseIteratorReplaceUsesSelfTest::destroy,
        delete: |p0| unsafe {
            NodeTestNodeUseIteratorReplaceUsesSelfTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodeTestNodeUseIteratorReplaceUsesSelfTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestReplaceInputTest {
    pub base: NodeTest,
}

impl NodeTestReplaceInputTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            graph = TFGraph::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let n0 = TFGraph::new_node_2(graph, OP0.p());
        let n1 = TFGraph::new_node_2(graph, OP0.p());
        let n2 = TFGraph::new_node_2(graph, OP0.p());
        let n3 = TFGraph::new_node_node_node_operator_3(graph, OP3.p(), n0, n1, n2);
        let n4 = TFGraph::new_node_2(graph, OP0.p());
        check_uses!(n0, n3);
        check_uses!(n1, n3);
        check_uses!(n2, n3);
        check_uses!(n3, 1usize as *mut Node);
        check_uses!(n4, 1usize as *mut Node);
        check_inputs!(n3, n0, n1, n2);
        Node::replace_input(n3, 1, n4);
        check_uses!(n1, 1usize as *mut Node);
        check_uses!(n4, n3);
        let mut array: [*mut Node; 3] = [n0, n4, n2];
        let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
        check_inputs_3(n3, &raw mut array as *mut *mut Node, size);
    }
}

pub static NODE_TEST_REPLACE_INPUT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_replace_input_test_test_info() {
    *NODE_TEST_REPLACE_INPUT_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrNodeTestReplaceInputTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"ReplaceInput".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        441,
                    );
                    t_2.live()
                },
                get_type_id_node_test(),
                SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                    441,
                ),
                SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                    441,
                ),
                UniquePtrNodeTestReplaceInputTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestReplaceInputTest>>(
                        TestFactoryImplVtable::<NodeTestReplaceInputTest>::new_node_test_replace_input_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl NodeTestReplaceInputTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) = &raw const NODE_TEST_REPLACE_INPUT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestReplaceInputTestVtable {
    pub destroy: unsafe fn(*mut NodeTestReplaceInputTest),
    pub delete: unsafe fn(*mut NodeTestReplaceInputTest),
    pub set_up: unsafe fn(*mut NodeTestReplaceInputTest),
    pub tear_down: unsafe fn(*mut NodeTestReplaceInputTest),
    pub test_body: unsafe fn(*mut NodeTestReplaceInputTest),
    pub setup: unsafe fn(*mut NodeTestReplaceInputTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_REPLACE_INPUT_TEST_VTABLE: rt::Const<(rt::VTable<NodeTestReplaceInputTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTestReplaceInputTestVtable {
            destroy: NodeTestReplaceInputTest::destroy,
            delete: |p0| unsafe {
                NodeTestReplaceInputTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NodeTestReplaceInputTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestOwnedByGraphTest {
    pub base: NodeTest,
}

impl NodeTestOwnedByGraphTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            graph = TFGraph::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let n0 = TFGraph::new_node_2(graph, OP0.p());
        let n1 = TFGraph::new_node_2(graph, OP0.p());
        check!(!Node::owned_by(n0, n1), c"!n0->OwnedBy(n1)");
        check!(!Node::owned_by(n1, n0), c"!n1->OwnedBy(n0)");
        let n2 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
        check!(Node::owned_by(n0, n2), c"n0->OwnedBy(n2)");
        check!(!Node::owned_by(n2, n0), c"!n2->OwnedBy(n0)");
        let n3 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
        check!(!Node::owned_by(n0, n2), c"!n0->OwnedBy(n2)");
        check!(!Node::owned_by(n0, n3), c"!n0->OwnedBy(n3)");
        check!(!Node::owned_by(n2, n0), c"!n2->OwnedBy(n0)");
        check!(!Node::owned_by(n3, n0), c"!n3->OwnedBy(n0)");
        let n0 = TFGraph::new_node_2(graph, OP0.p());
        let n1 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
        check!(Node::owned_by(n0, n1), c"n0->OwnedBy(n1)");
        check!(!Node::owned_by(n1, n0), c"!n1->OwnedBy(n0)");
        let n2 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
        check!(!Node::owned_by(n0, n1), c"!n0->OwnedBy(n1)");
        check!(!Node::owned_by(n0, n2), c"!n0->OwnedBy(n2)");
        check!(!Node::owned_by(n1, n0), c"!n1->OwnedBy(n0)");
        check!(!Node::owned_by(n1, n2), c"!n1->OwnedBy(n2)");
        check!(!Node::owned_by(n2, n0), c"!n2->OwnedBy(n0)");
        check!(!Node::owned_by(n2, n1), c"!n2->OwnedBy(n1)");
        let n3 = TFGraph::new_node_2(graph, OP0.p());
        Node::replace_input(n2, 0, n3);
        check!(Node::owned_by(n0, n1), c"n0->OwnedBy(n1)");
        check!(!Node::owned_by(n1, n0), c"!n1->OwnedBy(n0)");
        check!(!Node::owned_by(n1, n0), c"!n1->OwnedBy(n0)");
        check!(!Node::owned_by(n1, n2), c"!n1->OwnedBy(n2)");
        check!(!Node::owned_by(n2, n0), c"!n2->OwnedBy(n0)");
        check!(!Node::owned_by(n2, n1), c"!n2->OwnedBy(n1)");
        check!(Node::owned_by(n3, n2), c"n3->OwnedBy(n2)");
        check!(!Node::owned_by(n2, n3), c"!n2->OwnedBy(n3)");
    }
}

pub static NODE_TEST_OWNED_BY_GRAPH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_owned_by_graph_test_test_info() {
    *NODE_TEST_OWNED_BY_GRAPH_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrNodeTestOwnedByGraphTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"OwnedByGraph".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        465,
                    );
                    t_2.live()
                },
                get_type_id_node_test(),
                SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                    465,
                ),
                SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                    465,
                ),
                UniquePtrNodeTestOwnedByGraphTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestOwnedByGraphTest>>(
                        TestFactoryImplVtable::<NodeTestOwnedByGraphTest>::new_node_test_owned_by_graph_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl NodeTestOwnedByGraphTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_TEST_OWNED_BY_GRAPH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestOwnedByGraphTestVtable {
    pub destroy: unsafe fn(*mut NodeTestOwnedByGraphTest),
    pub delete: unsafe fn(*mut NodeTestOwnedByGraphTest),
    pub set_up: unsafe fn(*mut NodeTestOwnedByGraphTest),
    pub tear_down: unsafe fn(*mut NodeTestOwnedByGraphTest),
    pub test_body: unsafe fn(*mut NodeTestOwnedByGraphTest),
    pub setup: unsafe fn(*mut NodeTestOwnedByGraphTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_OWNED_BY_GRAPH_TEST_VTABLE: rt::Const<(rt::VTable<NodeTestOwnedByGraphTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTestOwnedByGraphTestVtable {
            destroy: NodeTestOwnedByGraphTest::destroy,
            delete: |p0| unsafe {
                NodeTestOwnedByGraphTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NodeTestOwnedByGraphTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestUsesTest {
    pub base: NodeTest,
}

impl NodeTestUsesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            graph = TFGraph::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let n0 = TFGraph::new_node_2(graph, OP0.p());
        let n1 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
        check_uses!(n0, n1);
        check_uses!(n1, 1usize as *mut Node);
        let n2 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
        check_uses!(n0, n1, n2);
        check_uses!(n2, 1usize as *mut Node);
        let n3 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
        {
            let mut array: [*mut Node; 3] = [n1, n2, n3];
            let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
            check_use_chain(n0, &raw mut array as *mut *mut Node, size);
        }
        check_uses_2!(n3, 1usize as *mut Node);
    }
}

pub static NODE_TEST_USES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_uses_test_test_info() {
    *NODE_TEST_USES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeTestUsesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Uses".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    513,
                );
                t_2.live()
            },
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                513,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                513,
            ),
            UniquePtrNodeTestUsesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestUsesTest>>(TestFactoryImplVtable::<
                    NodeTestUsesTest,
                >::new_node_test_uses_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTestUsesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) = &raw const NODE_TEST_USES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestUsesTestVtable {
    pub destroy: unsafe fn(*mut NodeTestUsesTest),
    pub delete: unsafe fn(*mut NodeTestUsesTest),
    pub set_up: unsafe fn(*mut NodeTestUsesTest),
    pub tear_down: unsafe fn(*mut NodeTestUsesTest),
    pub test_body: unsafe fn(*mut NodeTestUsesTest),
    pub setup: unsafe fn(*mut NodeTestUsesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_USES_TEST_VTABLE: rt::Const<(rt::VTable<NodeTestUsesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTestUsesTestVtable {
            destroy: NodeTestUsesTest::destroy,
            delete: |p0| unsafe {
                NodeTestUsesTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NodeTestUsesTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestInputsTest {
    pub base: NodeTest,
}

impl NodeTestInputsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            graph = TFGraph::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let n0 = TFGraph::new_node_2(graph, OP0.p());
        let n1 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
        let n2 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
        let n3 = TFGraph::new_node_node_node_operator_3(graph, OP3.p(), n0, n1, n2);
        check_inputs!(n3, n0, n1, n2);
        let n4 = TFGraph::new_node_node_node_operator_3(graph, OP3.p(), n0, n1, n2);
        Node::append_input(n3, TFGraph::zone(graph), n4);
        {
            let mut array: [*mut Node; 4] = [n0, n1, n2, n4];
            let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
            check_inputs_3(n3, &raw mut array as *mut *mut Node, size);
        }
        check_uses!(n4, n3);
        Node::append_input(n3, TFGraph::zone(graph), n4);
        {
            let mut array: [*mut Node; 5] = [n0, n1, n2, n4, n4];
            let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
            check_inputs_3(n3, &raw mut array as *mut *mut Node, size);
        }
        check_uses_3!(n4, n3);
        let n5 = TFGraph::new_node_operator_node(graph, OP1.p(), n4);
        let mut array: [*mut Node; 3] = [n3, n3, n5];
        let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
        check_use_chain(n4, &raw mut array as *mut *mut Node, size);
    }
}

pub static NODE_TEST_INPUTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_inputs_test_test_info() {
    *NODE_TEST_INPUTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeTestInputsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Inputs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    533,
                );
                t_2.live()
            },
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                533,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                533,
            ),
            UniquePtrNodeTestInputsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestInputsTest>>(TestFactoryImplVtable::<
                    NodeTestInputsTest,
                >::new_node_test_inputs_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTestInputsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) = &raw const NODE_TEST_INPUTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestInputsTestVtable {
    pub destroy: unsafe fn(*mut NodeTestInputsTest),
    pub delete: unsafe fn(*mut NodeTestInputsTest),
    pub set_up: unsafe fn(*mut NodeTestInputsTest),
    pub tear_down: unsafe fn(*mut NodeTestInputsTest),
    pub test_body: unsafe fn(*mut NodeTestInputsTest),
    pub setup: unsafe fn(*mut NodeTestInputsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_INPUTS_TEST_VTABLE: rt::Const<(rt::VTable<NodeTestInputsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTestInputsTestVtable {
            destroy: NodeTestInputsTest::destroy,
            delete: |p0| unsafe {
                NodeTestInputsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NodeTestInputsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestInsertInputsTest {
    pub base: NodeTest,
}

impl NodeTestInsertInputsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            graph = TFGraph::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let n0 = TFGraph::new_node_2(graph, OP0.p());
        let n1 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
        let n2 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
        {
            let node = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
            Node::insert_inputs(node, TFGraph::zone(graph), 0, 1);
            Node::replace_input(node, 0, n1);
            let mut array: [*mut Node; 2] = [n1, n0];
            let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
            check_inputs_3(node, &raw mut array as *mut *mut Node, size);
        }
        {
            let node = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
            Node::insert_inputs(node, TFGraph::zone(graph), 0, 2);
            Node::replace_input(node, 0, node);
            Node::replace_input(node, 1, n2);
            let mut array: [*mut Node; 3] = [node, n2, n0];
            let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
            check_inputs_3(node, &raw mut array as *mut *mut Node, size);
        }
        {
            let node = TFGraph::new_node_node_node_operator_3(graph, OP3.p(), n0, n1, n2);
            Node::insert_inputs(node, TFGraph::zone(graph), 0, 1);
            Node::replace_input(node, 0, node);
            check_inputs!(node, node, n0, n1, n2);
        }
        {
            let node = TFGraph::new_node_node_node_operator_3(graph, OP3.p(), n0, n1, n2);
            Node::insert_inputs(node, TFGraph::zone(graph), 1, 1);
            Node::replace_input(node, 1, node);
            check_inputs!(node, n0, node, n1, n2);
        }
        {
            let node = TFGraph::new_node_node_node_operator_3(graph, OP3.p(), n0, n1, n2);
            Node::insert_inputs(node, TFGraph::zone(graph), 2, 1);
            Node::replace_input(node, 2, node);
            check_inputs!(node, n0, n1, node, n2);
        }
        {
            let node = TFGraph::new_node_node_node_operator_3(graph, OP3.p(), n0, n1, n2);
            Node::insert_inputs(node, TFGraph::zone(graph), 2, 1);
            Node::replace_input(node, 2, node);
            check_inputs!(node, n0, n1, node, n2);
        }
        {
            let node = TFGraph::new_node_node_node_operator_3(graph, OP3.p(), n0, n1, n2);
            Node::insert_inputs(node, TFGraph::zone(graph), 0, 4);
            Node::replace_input(node, 0, node);
            Node::replace_input(node, 1, node);
            Node::replace_input(node, 2, node);
            Node::replace_input(node, 3, node);
            let mut array: [*mut Node; 7] = [node, node, node, node, n0, n1, n2];
            let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
            check_inputs_3(node, &raw mut array as *mut *mut Node, size);
        }
        {
            let node = TFGraph::new_node_node_node_operator_3(graph, OP3.p(), n0, n1, n2);
            Node::insert_inputs(node, TFGraph::zone(graph), 1, 4);
            Node::replace_input(node, 1, node);
            Node::replace_input(node, 2, node);
            Node::replace_input(node, 3, node);
            Node::replace_input(node, 4, node);
            let mut array: [*mut Node; 7] = [n0, node, node, node, node, n1, n2];
            let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
            check_inputs_3(node, &raw mut array as *mut *mut Node, size);
        }
        let node = TFGraph::new_node_node_node_operator_3(graph, OP3.p(), n0, n1, n2);
        Node::insert_inputs(node, TFGraph::zone(graph), 2, 4);
        Node::replace_input(node, 2, node);
        Node::replace_input(node, 3, node);
        Node::replace_input(node, 4, node);
        Node::replace_input(node, 5, node);
        let mut array: [*mut Node; 7] = [n0, n1, node, node, node, node, n2];
        let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
        check_inputs_3(node, &raw mut array as *mut *mut Node, size);
    }
}

pub static NODE_TEST_INSERT_INPUTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_insert_inputs_test_test_info() {
    *NODE_TEST_INSERT_INPUTS_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrNodeTestInsertInputsTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"InsertInputs".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        559,
                    );
                    t_2.live()
                },
                get_type_id_node_test(),
                SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                    559,
                ),
                SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                    559,
                ),
                UniquePtrNodeTestInsertInputsTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestInsertInputsTest>>(
                        TestFactoryImplVtable::<NodeTestInsertInputsTest>::new_node_test_insert_inputs_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl NodeTestInsertInputsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) = &raw const NODE_TEST_INSERT_INPUTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestInsertInputsTestVtable {
    pub destroy: unsafe fn(*mut NodeTestInsertInputsTest),
    pub delete: unsafe fn(*mut NodeTestInsertInputsTest),
    pub set_up: unsafe fn(*mut NodeTestInsertInputsTest),
    pub tear_down: unsafe fn(*mut NodeTestInsertInputsTest),
    pub test_body: unsafe fn(*mut NodeTestInsertInputsTest),
    pub setup: unsafe fn(*mut NodeTestInsertInputsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_INSERT_INPUTS_TEST_VTABLE: rt::Const<(rt::VTable<NodeTestInsertInputsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTestInsertInputsTestVtable {
            destroy: NodeTestInsertInputsTest::destroy,
            delete: |p0| unsafe {
                NodeTestInsertInputsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NodeTestInsertInputsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestRemoveInputTest {
    pub base: NodeTest,
}

impl NodeTestRemoveInputTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            graph = TFGraph::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let n0 = TFGraph::new_node_2(graph, OP0.p());
        let n1 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
        let n2 = TFGraph::new_node_node_operator_node(graph, OP2.p(), n0, n1);
        check_inputs!(n0, 1usize as *mut Node);
        check_inputs!(n1, n0);
        check_inputs!(n2, n0, n1);
        check_uses!(n0, n1, n2);
        Node::remove_input(n1, 0);
        check_inputs!(n1, 1usize as *mut Node);
        check_uses!(n0, n2);
        Node::remove_input(n2, 0);
        check_inputs!(n2, n1);
        check_uses!(n0, 1usize as *mut Node);
        check_uses!(n1, n2);
        Node::remove_input(n2, 0);
        check_inputs!(n2, 1usize as *mut Node);
        check_uses!(n0, 1usize as *mut Node);
        check_uses!(n1, 1usize as *mut Node);
        check_uses_2!(n2, 1usize as *mut Node);
    }
}

pub static NODE_TEST_REMOVE_INPUT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_remove_input_test_test_info() {
    *NODE_TEST_REMOVE_INPUT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeTestRemoveInputTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RemoveInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    632,
                );
                t_2.live()
            },
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                632,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                632,
            ),
            UniquePtrNodeTestRemoveInputTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<NodeTestRemoveInputTest>>(TestFactoryImplVtable::<
                        NodeTestRemoveInputTest,
                    >::new_node_test_remove_input_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTestRemoveInputTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) = &raw const NODE_TEST_REMOVE_INPUT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestRemoveInputTestVtable {
    pub destroy: unsafe fn(*mut NodeTestRemoveInputTest),
    pub delete: unsafe fn(*mut NodeTestRemoveInputTest),
    pub set_up: unsafe fn(*mut NodeTestRemoveInputTest),
    pub tear_down: unsafe fn(*mut NodeTestRemoveInputTest),
    pub test_body: unsafe fn(*mut NodeTestRemoveInputTest),
    pub setup: unsafe fn(*mut NodeTestRemoveInputTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_REMOVE_INPUT_TEST_VTABLE: rt::Const<(rt::VTable<NodeTestRemoveInputTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTestRemoveInputTestVtable {
            destroy: NodeTestRemoveInputTest::destroy,
            delete: |p0| unsafe {
                NodeTestRemoveInputTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NodeTestRemoveInputTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestAppendInputsAndIteratorTest {
    pub base: NodeTest,
}

impl NodeTestAppendInputsAndIteratorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            graph = TFGraph::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let n0 = TFGraph::new_node_2(graph, OP0.p());
        let n1 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
        let n2 = TFGraph::new_node_node_operator_node(graph, OP2.p(), n0, n1);
        check_inputs!(n0, 1usize as *mut Node);
        check_inputs!(n1, n0);
        check_inputs!(n2, n0, n1);
        check_uses!(n0, n1, n2);
        let n3 = TFGraph::new_node_2(graph, OP0.p());
        Node::append_input(n2, TFGraph::zone(graph), n3);
        check_inputs!(n2, n0, n1, n3);
        check_uses_2!(n3, n2);
    }
}

pub static NODE_TEST_APPEND_INPUTS_AND_ITERATOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_append_inputs_and_iterator_test_test_info() {
    *NODE_TEST_APPEND_INPUTS_AND_ITERATOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeTestAppendInputsAndIteratorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AppendInputsAndIterator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    660,
                );
                t_2.live()
            },
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                660,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                660,
            ),
            UniquePtrNodeTestAppendInputsAndIteratorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestAppendInputsAndIteratorTest>>(TestFactoryImplVtable::<NodeTestAppendInputsAndIteratorTest>::new_node_test_append_inputs_and_iterator_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTestAppendInputsAndIteratorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_TEST_APPEND_INPUTS_AND_ITERATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestAppendInputsAndIteratorTestVtable {
    pub destroy: unsafe fn(*mut NodeTestAppendInputsAndIteratorTest),
    pub delete: unsafe fn(*mut NodeTestAppendInputsAndIteratorTest),
    pub set_up: unsafe fn(*mut NodeTestAppendInputsAndIteratorTest),
    pub tear_down: unsafe fn(*mut NodeTestAppendInputsAndIteratorTest),
    pub test_body: unsafe fn(*mut NodeTestAppendInputsAndIteratorTest),
    pub setup: unsafe fn(*mut NodeTestAppendInputsAndIteratorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_APPEND_INPUTS_AND_ITERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<NodeTestAppendInputsAndIteratorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeTestAppendInputsAndIteratorTestVtable {
        destroy: NodeTestAppendInputsAndIteratorTest::destroy,
        delete: |p0| unsafe {
            NodeTestAppendInputsAndIteratorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodeTestAppendInputsAndIteratorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestNullInputsSimpleTest {
    pub base: NodeTest,
}

impl NodeTestNullInputsSimpleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            graph = TFGraph::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let n0 = TFGraph::new_node_2(graph, OP0.p());
        let n1 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
        let n2 = TFGraph::new_node_node_operator_node(graph, OP2.p(), n0, n1);
        check_inputs!(n0, 1usize as *mut Node);
        check_inputs!(n1, n0);
        check_inputs!(n2, n0, n1);
        check_uses!(n0, n1, n2);
        Node::replace_input(n2, 0, std::ptr::null_mut::<Node>());
        check_inputs!(n2, std::ptr::null_mut::<Node>(), n1);
        check_uses!(n0, n1);
        Node::replace_input(n2, 1, std::ptr::null_mut::<Node>());
        check_inputs_2!(n2, std::ptr::null_mut::<Node>());
        check_uses_2!(n1, 1usize as *mut Node);
    }
}

pub static NODE_TEST_NULL_INPUTS_SIMPLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_null_inputs_simple_test_test_info() {
    *NODE_TEST_NULL_INPUTS_SIMPLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeTestNullInputsSimpleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NullInputsSimple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    680,
                );
                t_2.live()
            },
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                680,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                680,
            ),
            UniquePtrNodeTestNullInputsSimpleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestNullInputsSimpleTest>>(
                    TestFactoryImplVtable::<NodeTestNullInputsSimpleTest>::new_node_test_null_inputs_simple_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTestNullInputsSimpleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_TEST_NULL_INPUTS_SIMPLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestNullInputsSimpleTestVtable {
    pub destroy: unsafe fn(*mut NodeTestNullInputsSimpleTest),
    pub delete: unsafe fn(*mut NodeTestNullInputsSimpleTest),
    pub set_up: unsafe fn(*mut NodeTestNullInputsSimpleTest),
    pub tear_down: unsafe fn(*mut NodeTestNullInputsSimpleTest),
    pub test_body: unsafe fn(*mut NodeTestNullInputsSimpleTest),
    pub setup: unsafe fn(*mut NodeTestNullInputsSimpleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_NULL_INPUTS_SIMPLE_TEST_VTABLE: rt::Const<(rt::VTable<NodeTestNullInputsSimpleTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTestNullInputsSimpleTestVtable {
            destroy: NodeTestNullInputsSimpleTest::destroy,
            delete: |p0| unsafe {
                NodeTestNullInputsSimpleTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NodeTestNullInputsSimpleTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestNullInputsAppendedTest {
    pub base: NodeTest,
}

impl NodeTestNullInputsAppendedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            graph = TFGraph::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let n0 = TFGraph::new_node_2(graph, OP0.p());
        let n1 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
        let n2 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
        let n3 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
        Node::append_input(n3, TFGraph::zone(graph), n1);
        Node::append_input(n3, TFGraph::zone(graph), n2);
        check_inputs!(n3, n0, n1, n2);
        {
            let mut array: [*mut Node; 3] = [n1, n2, n3];
            let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
            check_use_chain(n0, &raw mut array as *mut *mut Node, size);
        }
        check_uses!(n1, n3);
        check_uses!(n2, n3);
        Node::replace_input(n3, 1, std::ptr::null_mut::<Node>());
        check_uses!(n1, 1usize as *mut Node);
        let mut array: [*mut Node; 3] = [n0, std::ptr::null_mut::<Node>(), n2];
        let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
        check_inputs_3(n3, &raw mut array as *mut *mut Node, size);
    }
}

pub static NODE_TEST_NULL_INPUTS_APPENDED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_null_inputs_appended_test_test_info() {
    *NODE_TEST_NULL_INPUTS_APPENDED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeTestNullInputsAppendedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NullInputsAppended".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    705,
                );
                t_2.live()
            },
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                705,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                705,
            ),
            UniquePtrNodeTestNullInputsAppendedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestNullInputsAppendedTest>>(
                    TestFactoryImplVtable::<NodeTestNullInputsAppendedTest>::new_node_test_null_inputs_appended_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTestNullInputsAppendedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_TEST_NULL_INPUTS_APPENDED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestNullInputsAppendedTestVtable {
    pub destroy: unsafe fn(*mut NodeTestNullInputsAppendedTest),
    pub delete: unsafe fn(*mut NodeTestNullInputsAppendedTest),
    pub set_up: unsafe fn(*mut NodeTestNullInputsAppendedTest),
    pub tear_down: unsafe fn(*mut NodeTestNullInputsAppendedTest),
    pub test_body: unsafe fn(*mut NodeTestNullInputsAppendedTest),
    pub setup: unsafe fn(*mut NodeTestNullInputsAppendedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_NULL_INPUTS_APPENDED_TEST_VTABLE: rt::Const<(rt::VTable<NodeTestNullInputsAppendedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTestNullInputsAppendedTestVtable {
            destroy: NodeTestNullInputsAppendedTest::destroy,
            delete: |p0| unsafe {
                NodeTestNullInputsAppendedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NodeTestNullInputsAppendedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestReplaceUsesFromAppendedInputsTest {
    pub base: NodeTest,
}

impl NodeTestReplaceUsesFromAppendedInputsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            graph = TFGraph::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let n0 = TFGraph::new_node_2(graph, OP0.p());
        let n1 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
        let n2 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
        let n3 = TFGraph::new_node_2(graph, OP0.p());
        check_inputs!(n2, n0);
        Node::append_input(n2, TFGraph::zone(graph), n1);
        check_inputs!(n2, n0, n1);
        check_uses!(n1, n2);
        Node::append_input(n2, TFGraph::zone(graph), n0);
        {
            let mut array: [*mut Node; 3] = [n0, n1, n0];
            let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
            check_inputs_3(n2, &raw mut array as *mut *mut Node, size);
        }
        check_uses!(n1, n2);
        {
            let mut array: [*mut Node; 3] = [n2, n1, n2];
            let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
            check_use_chain(n0, &raw mut array as *mut *mut Node, size);
        }
        Node::replace_uses(n0, n3);
        check_uses!(n0, 1usize as *mut Node);
        {
            let mut array: [*mut Node; 3] = [n3, n1, n3];
            let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
            check_inputs_3(n2, &raw mut array as *mut *mut Node, size);
        }
        let mut array: [*mut Node; 3] = [n2, n1, n2];
        let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
        check_use_chain(n3, &raw mut array as *mut *mut Node, size);
    }
}

pub static NODE_TEST_REPLACE_USES_FROM_APPENDED_INPUTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_replace_uses_from_appended_inputs_test_test_info() {
    *NODE_TEST_REPLACE_USES_FROM_APPENDED_INPUTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeTestReplaceUsesFromAppendedInputsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReplaceUsesFromAppendedInputs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    726,
                );
                t_2.live()
            },
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                726,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                726,
            ),
            UniquePtrNodeTestReplaceUsesFromAppendedInputsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestReplaceUsesFromAppendedInputsTest>>(TestFactoryImplVtable::<NodeTestReplaceUsesFromAppendedInputsTest>::new_node_test_replace_uses_from_appended_inputs_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTestReplaceUsesFromAppendedInputsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_TEST_REPLACE_USES_FROM_APPENDED_INPUTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestReplaceUsesFromAppendedInputsTestVtable {
    pub destroy: unsafe fn(*mut NodeTestReplaceUsesFromAppendedInputsTest),
    pub delete: unsafe fn(*mut NodeTestReplaceUsesFromAppendedInputsTest),
    pub set_up: unsafe fn(*mut NodeTestReplaceUsesFromAppendedInputsTest),
    pub tear_down: unsafe fn(*mut NodeTestReplaceUsesFromAppendedInputsTest),
    pub test_body: unsafe fn(*mut NodeTestReplaceUsesFromAppendedInputsTest),
    pub setup: unsafe fn(*mut NodeTestReplaceUsesFromAppendedInputsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_REPLACE_USES_FROM_APPENDED_INPUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<NodeTestReplaceUsesFromAppendedInputsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeTestReplaceUsesFromAppendedInputsTestVtable {
        destroy: NodeTestReplaceUsesFromAppendedInputsTest::destroy,
        delete: |p0| unsafe {
            NodeTestReplaceUsesFromAppendedInputsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodeTestReplaceUsesFromAppendedInputsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestReplaceInputMultipleUsesTest {
    pub base: NodeTest,
}

impl NodeTestReplaceInputMultipleUsesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            graph = TFGraph::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let n0 = TFGraph::new_node_2(graph, OP0.p());
        let n1 = TFGraph::new_node_2(graph, OP0.p());
        let n2 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
        Node::replace_input(n2, 0, n1);
        check_eq!(0, Node::use_count(n0), c"0 == n0->UseCount()");
        check_eq!(1, Node::use_count(n1), c"1 == n1->UseCount()");
        let n3 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
        Node::replace_input(n3, 0, n1);
        check_eq!(0, Node::use_count(n0), c"0 == n0->UseCount()");
        check_eq!(2, Node::use_count(n1), c"2 == n1->UseCount()");
    }
}

pub static NODE_TEST_REPLACE_INPUT_MULTIPLE_USES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_replace_input_multiple_uses_test_test_info() {
    *NODE_TEST_REPLACE_INPUT_MULTIPLE_USES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeTestReplaceInputMultipleUsesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReplaceInputMultipleUses".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    752,
                );
                t_2.live()
            },
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                752,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                752,
            ),
            UniquePtrNodeTestReplaceInputMultipleUsesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestReplaceInputMultipleUsesTest>>(TestFactoryImplVtable::<NodeTestReplaceInputMultipleUsesTest>::new_node_test_replace_input_multiple_uses_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTestReplaceInputMultipleUsesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_TEST_REPLACE_INPUT_MULTIPLE_USES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestReplaceInputMultipleUsesTestVtable {
    pub destroy: unsafe fn(*mut NodeTestReplaceInputMultipleUsesTest),
    pub delete: unsafe fn(*mut NodeTestReplaceInputMultipleUsesTest),
    pub set_up: unsafe fn(*mut NodeTestReplaceInputMultipleUsesTest),
    pub tear_down: unsafe fn(*mut NodeTestReplaceInputMultipleUsesTest),
    pub test_body: unsafe fn(*mut NodeTestReplaceInputMultipleUsesTest),
    pub setup: unsafe fn(*mut NodeTestReplaceInputMultipleUsesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_REPLACE_INPUT_MULTIPLE_USES_TEST_VTABLE: rt::Const<(
    rt::VTable<NodeTestReplaceInputMultipleUsesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeTestReplaceInputMultipleUsesTestVtable {
        destroy: NodeTestReplaceInputMultipleUsesTest::destroy,
        delete: |p0| unsafe {
            NodeTestReplaceInputMultipleUsesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodeTestReplaceInputMultipleUsesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestTrimInputCountInlineTest {
    pub base: NodeTest,
}

impl NodeTestTrimInputCountInlineTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            graph = TFGraph::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        {
            let n0 = TFGraph::new_node_2(graph, OP0.p());
            let n1 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
            Node::trim_input_count(n1, 1);
            check_inputs!(n1, n0);
            check_uses_2!(n0, n1);
        }
        {
            let n0 = TFGraph::new_node_2(graph, OP0.p());
            let n1 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
            Node::trim_input_count(n1, 0);
            check_inputs!(n1, 1usize as *mut Node);
            check_uses_2!(n0, 1usize as *mut Node);
        }
        {
            let n0 = TFGraph::new_node_2(graph, OP0.p());
            let n1 = TFGraph::new_node_2(graph, OP0.p());
            let n2 = TFGraph::new_node_node_operator_node(graph, OP2.p(), n0, n1);
            Node::trim_input_count(n2, 2);
            check_inputs!(n2, n0, n1);
            check_uses!(n0, n2);
            check_uses_2!(n1, n2);
        }
        {
            let n0 = TFGraph::new_node_2(graph, OP0.p());
            let n1 = TFGraph::new_node_2(graph, OP0.p());
            let n2 = TFGraph::new_node_node_operator_node(graph, OP2.p(), n0, n1);
            Node::trim_input_count(n2, 1);
            check_inputs!(n2, n0);
            check_uses!(n0, n2);
            check_uses_2!(n1, 1usize as *mut Node);
        }
        {
            let n0 = TFGraph::new_node_2(graph, OP0.p());
            let n1 = TFGraph::new_node_2(graph, OP0.p());
            let n2 = TFGraph::new_node_node_operator_node(graph, OP2.p(), n0, n1);
            Node::trim_input_count(n2, 0);
            check_inputs!(n2, 1usize as *mut Node);
            check_uses!(n0, 1usize as *mut Node);
            check_uses_2!(n1, 1usize as *mut Node);
        }
        {
            let n0 = TFGraph::new_node_2(graph, OP0.p());
            let n2 = TFGraph::new_node_node_operator_node(graph, OP2.p(), n0, n0);
            Node::trim_input_count(n2, 1);
            check_inputs!(n2, n0);
            check_uses_2!(n0, n2);
        }
        let n0 = TFGraph::new_node_2(graph, OP0.p());
        let n2 = TFGraph::new_node_node_operator_node(graph, OP2.p(), n0, n0);
        Node::trim_input_count(n2, 0);
        check_inputs!(n2, 1usize as *mut Node);
        check_uses_2!(n0, 1usize as *mut Node);
    }
}

pub static NODE_TEST_TRIM_INPUT_COUNT_INLINE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_trim_input_count_inline_test_test_info() {
    *NODE_TEST_TRIM_INPUT_COUNT_INLINE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeTestTrimInputCountInlineTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TrimInputCountInline".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    768,
                );
                t_2.live()
            },
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                768,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                768,
            ),
            UniquePtrNodeTestTrimInputCountInlineTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestTrimInputCountInlineTest>>(TestFactoryImplVtable::<NodeTestTrimInputCountInlineTest>::new_node_test_trim_input_count_inline_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTestTrimInputCountInlineTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_TEST_TRIM_INPUT_COUNT_INLINE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestTrimInputCountInlineTestVtable {
    pub destroy: unsafe fn(*mut NodeTestTrimInputCountInlineTest),
    pub delete: unsafe fn(*mut NodeTestTrimInputCountInlineTest),
    pub set_up: unsafe fn(*mut NodeTestTrimInputCountInlineTest),
    pub tear_down: unsafe fn(*mut NodeTestTrimInputCountInlineTest),
    pub test_body: unsafe fn(*mut NodeTestTrimInputCountInlineTest),
    pub setup: unsafe fn(*mut NodeTestTrimInputCountInlineTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_TRIM_INPUT_COUNT_INLINE_TEST_VTABLE: rt::Const<(
    rt::VTable<NodeTestTrimInputCountInlineTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeTestTrimInputCountInlineTestVtable {
        destroy: NodeTestTrimInputCountInlineTest::destroy,
        delete: |p0| unsafe {
            NodeTestTrimInputCountInlineTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodeTestTrimInputCountInlineTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestTrimInputCountOutOfLine1Test {
    pub base: NodeTest,
}

impl NodeTestTrimInputCountOutOfLine1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            graph = TFGraph::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        {
            let n0 = TFGraph::new_node_2(graph, OP0.p());
            let n1 = TFGraph::new_node_2(graph, OP0.p());
            Node::append_input(n1, TFGraph::zone(graph), n0);
            check_inputs!(n1, n0);
            check_uses!(n0, n1);
            Node::trim_input_count(n1, 1);
            check_inputs!(n1, n0);
            check_uses_2!(n0, n1);
        }
        let n0 = TFGraph::new_node_2(graph, OP0.p());
        let n1 = TFGraph::new_node_2(graph, OP0.p());
        Node::append_input(n1, TFGraph::zone(graph), n0);
        check_eq!(1, Node::input_count(n1), c"1 == n1->InputCount()");
        Node::trim_input_count(n1, 0);
        check_eq!(0, Node::input_count(n1), c"0 == n1->InputCount()");
        check_eq!(0, Node::use_count(n0), c"0 == n0->UseCount()");
        {
            let n0 = TFGraph::new_node_2(graph, OP0.p());
            let n1 = TFGraph::new_node_2(graph, OP0.p());
            let n2 = TFGraph::new_node_2(graph, OP0.p());
            Node::append_input(n2, TFGraph::zone(graph), n0);
            Node::append_input(n2, TFGraph::zone(graph), n1);
            check_inputs!(n2, n0, n1);
            Node::trim_input_count(n2, 2);
            check_inputs!(n2, n0, n1);
            check_uses!(n0, n2);
            check_uses!(n1, n2);
            check_uses_2!(n2, 1usize as *mut Node);
        }
        {
            let n0 = TFGraph::new_node_2(graph, OP0.p());
            let n1 = TFGraph::new_node_2(graph, OP0.p());
            let n2 = TFGraph::new_node_2(graph, OP0.p());
            Node::append_input(n2, TFGraph::zone(graph), n0);
            Node::append_input(n2, TFGraph::zone(graph), n1);
            check_inputs!(n2, n0, n1);
            Node::trim_input_count(n2, 1);
            check_inputs!(n2, n0);
            check_uses!(n0, n2);
            check_uses!(n1, 1usize as *mut Node);
            check_uses_2!(n2, 1usize as *mut Node);
        }
        {
            let n0 = TFGraph::new_node_2(graph, OP0.p());
            let n1 = TFGraph::new_node_2(graph, OP0.p());
            let n2 = TFGraph::new_node_2(graph, OP0.p());
            Node::append_input(n2, TFGraph::zone(graph), n0);
            Node::append_input(n2, TFGraph::zone(graph), n1);
            check_inputs!(n2, n0, n1);
            Node::trim_input_count(n2, 0);
            check_inputs!(n2, 1usize as *mut Node);
            check_uses!(n0, 1usize as *mut Node);
            check_uses!(n1, 1usize as *mut Node);
            check_uses_2!(n2, 1usize as *mut Node);
        }
        {
            let n0 = TFGraph::new_node_2(graph, OP0.p());
            let n2 = TFGraph::new_node_2(graph, OP0.p());
            Node::append_input(n2, TFGraph::zone(graph), n0);
            Node::append_input(n2, TFGraph::zone(graph), n0);
            check_inputs_2!(n2, n0);
            check_uses_3!(n0, n2);
            Node::trim_input_count(n2, 1);
            check_inputs!(n2, n0);
            check_uses_2!(n0, n2);
        }
        let n0 = TFGraph::new_node_2(graph, OP0.p());
        let n2 = TFGraph::new_node_2(graph, OP0.p());
        Node::append_input(n2, TFGraph::zone(graph), n0);
        Node::append_input(n2, TFGraph::zone(graph), n0);
        check_inputs_2!(n2, n0);
        check_uses_3!(n0, n2);
        Node::trim_input_count(n2, 0);
        check_inputs!(n2, 1usize as *mut Node);
        check_uses_2!(n0, 1usize as *mut Node);
    }
}

pub static NODE_TEST_TRIM_INPUT_COUNT_OUT_OF_LINE1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_trim_input_count_out_of_line1_test_test_info() {
    *NODE_TEST_TRIM_INPUT_COUNT_OUT_OF_LINE1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeTestTrimInputCountOutOfLine1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TrimInputCountOutOfLine1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    834,
                );
                t_2.live()
            },
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                834,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                834,
            ),
            UniquePtrNodeTestTrimInputCountOutOfLine1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestTrimInputCountOutOfLine1Test>>(TestFactoryImplVtable::<NodeTestTrimInputCountOutOfLine1Test>::new_node_test_trim_input_count_out_of_line1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTestTrimInputCountOutOfLine1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_TEST_TRIM_INPUT_COUNT_OUT_OF_LINE1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestTrimInputCountOutOfLine1TestVtable {
    pub destroy: unsafe fn(*mut NodeTestTrimInputCountOutOfLine1Test),
    pub delete: unsafe fn(*mut NodeTestTrimInputCountOutOfLine1Test),
    pub set_up: unsafe fn(*mut NodeTestTrimInputCountOutOfLine1Test),
    pub tear_down: unsafe fn(*mut NodeTestTrimInputCountOutOfLine1Test),
    pub test_body: unsafe fn(*mut NodeTestTrimInputCountOutOfLine1Test),
    pub setup: unsafe fn(*mut NodeTestTrimInputCountOutOfLine1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_TRIM_INPUT_COUNT_OUT_OF_LINE1_TEST_VTABLE: rt::Const<(
    rt::VTable<NodeTestTrimInputCountOutOfLine1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeTestTrimInputCountOutOfLine1TestVtable {
        destroy: NodeTestTrimInputCountOutOfLine1Test::destroy,
        delete: |p0| unsafe {
            NodeTestTrimInputCountOutOfLine1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodeTestTrimInputCountOutOfLine1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestTrimInputCountOutOfLine2Test {
    pub base: NodeTest,
}

impl NodeTestTrimInputCountOutOfLine2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            graph = TFGraph::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        {
            let n0 = TFGraph::new_node_2(graph, OP0.p());
            let n1 = TFGraph::new_node_2(graph, OP0.p());
            let n2 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
            Node::append_input(n2, TFGraph::zone(graph), n1);
            check_inputs!(n2, n0, n1);
            Node::trim_input_count(n2, 2);
            check_inputs!(n2, n0, n1);
            check_uses!(n0, n2);
            check_uses!(n1, n2);
            check_uses_2!(n2, 1usize as *mut Node);
        }
        {
            let n0 = TFGraph::new_node_2(graph, OP0.p());
            let n1 = TFGraph::new_node_2(graph, OP0.p());
            let n2 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
            Node::append_input(n2, TFGraph::zone(graph), n1);
            check_inputs!(n2, n0, n1);
            Node::trim_input_count(n2, 1);
            check_inputs!(n2, n0);
            check_uses!(n0, n2);
            check_uses!(n1, 1usize as *mut Node);
            check_uses_2!(n2, 1usize as *mut Node);
        }
        {
            let n0 = TFGraph::new_node_2(graph, OP0.p());
            let n1 = TFGraph::new_node_2(graph, OP0.p());
            let n2 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
            Node::append_input(n2, TFGraph::zone(graph), n1);
            check_inputs!(n2, n0, n1);
            Node::trim_input_count(n2, 0);
            check_inputs!(n2, 1usize as *mut Node);
            check_uses!(n0, 1usize as *mut Node);
            check_uses!(n1, 1usize as *mut Node);
            check_uses_2!(n2, 1usize as *mut Node);
        }
        {
            let n0 = TFGraph::new_node_2(graph, OP0.p());
            let n2 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
            Node::append_input(n2, TFGraph::zone(graph), n0);
            check_inputs_2!(n2, n0);
            check_uses_3!(n0, n2);
            Node::trim_input_count(n2, 1);
            check_inputs!(n2, n0);
            check_uses!(n0, n2);
            check_uses_2!(n2, 1usize as *mut Node);
        }
        let n0 = TFGraph::new_node_2(graph, OP0.p());
        let n2 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
        Node::append_input(n2, TFGraph::zone(graph), n0);
        check_eq!(2, Node::input_count(n2), c"2 == n2->InputCount()");
        check_eq!(2, Node::use_count(n0), c"2 == n0->UseCount()");
        Node::trim_input_count(n2, 0);
        check_eq!(0, Node::input_count(n2), c"0 == n2->InputCount()");
        check_eq!(0, Node::use_count(n0), c"0 == n0->UseCount()");
        check_eq!(0, Node::use_count(n2), c"0 == n2->UseCount()");
    }
}

pub static NODE_TEST_TRIM_INPUT_COUNT_OUT_OF_LINE2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_trim_input_count_out_of_line2_test_test_info() {
    *NODE_TEST_TRIM_INPUT_COUNT_OUT_OF_LINE2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeTestTrimInputCountOutOfLine2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TrimInputCountOutOfLine2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    926,
                );
                t_2.live()
            },
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                926,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                926,
            ),
            UniquePtrNodeTestTrimInputCountOutOfLine2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestTrimInputCountOutOfLine2Test>>(TestFactoryImplVtable::<NodeTestTrimInputCountOutOfLine2Test>::new_node_test_trim_input_count_out_of_line2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTestTrimInputCountOutOfLine2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_TEST_TRIM_INPUT_COUNT_OUT_OF_LINE2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestTrimInputCountOutOfLine2TestVtable {
    pub destroy: unsafe fn(*mut NodeTestTrimInputCountOutOfLine2Test),
    pub delete: unsafe fn(*mut NodeTestTrimInputCountOutOfLine2Test),
    pub set_up: unsafe fn(*mut NodeTestTrimInputCountOutOfLine2Test),
    pub tear_down: unsafe fn(*mut NodeTestTrimInputCountOutOfLine2Test),
    pub test_body: unsafe fn(*mut NodeTestTrimInputCountOutOfLine2Test),
    pub setup: unsafe fn(*mut NodeTestTrimInputCountOutOfLine2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_TRIM_INPUT_COUNT_OUT_OF_LINE2_TEST_VTABLE: rt::Const<(
    rt::VTable<NodeTestTrimInputCountOutOfLine2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeTestTrimInputCountOutOfLine2TestVtable {
        destroy: NodeTestTrimInputCountOutOfLine2Test::destroy,
        delete: |p0| unsafe {
            NodeTestTrimInputCountOutOfLine2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodeTestTrimInputCountOutOfLine2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestNullAllInputsTest {
    pub base: NodeTest,
}

impl NodeTestNullAllInputsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            graph = TFGraph::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        for i in 0..2i32 {
            let n0 = TFGraph::new_node_2(graph, OP0.p());
            let n1 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
            let n2: *mut Node;
            if i == 0 {
                n2 = TFGraph::new_node_node_operator_node(graph, OP2.p(), n0, n1);
                let mut array: [*mut Node; 2] = [n0, n1];
                let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
                check_inputs_3(n2, &raw mut array as *mut *mut Node, size);
            } else {
                n2 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
                check_inputs!(n2, n0);
                Node::append_input(n2, TFGraph::zone(graph), n1); // with out-of-line input.
                let mut array: [*mut Node; 2] = [n0, n1];
                let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
                check_inputs_3(n2, &raw mut array as *mut *mut Node, size);
            }
            Node::null_all_inputs(n0);
            check_inputs!(n0, 1usize as *mut Node);
            check_uses!(n0, n1, n2);
            Node::null_all_inputs(n1);
            check_inputs!(n1, std::ptr::null_mut::<Node>());
            check_inputs!(n2, n0, n1);
            check_uses!(n0, n2);
            Node::null_all_inputs(n2);
            check_inputs!(n1, std::ptr::null_mut::<Node>());
            check_inputs_2!(n2, std::ptr::null_mut::<Node>());
            check_uses_2!(n0, 1usize as *mut Node);
        }
        let n0 = TFGraph::new_node_2(graph, OP0.p());
        let n1 = TFGraph::new_node_operator_node(graph, OP1.p(), n0);
        Node::replace_input(n1, 0, n1); // self-reference.
        check_inputs!(n0, 1usize as *mut Node);
        check_inputs!(n1, n1);
        check_uses!(n0, 1usize as *mut Node);
        check_uses!(n1, n1);
        Node::null_all_inputs(n1);
        check_inputs!(n0, 1usize as *mut Node);
        check_inputs!(n1, std::ptr::null_mut::<Node>());
        check_uses!(n0, 1usize as *mut Node);
        check_uses_2!(n1, 1usize as *mut Node);
    }
}

pub static NODE_TEST_NULL_ALL_INPUTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_null_all_inputs_test_test_info() {
    *NODE_TEST_NULL_ALL_INPUTS_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrNodeTestNullAllInputsTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"NullAllInputs".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        993,
                    );
                    t_2.live()
                },
                get_type_id_node_test(),
                SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                    993,
                ),
                SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                    993,
                ),
                UniquePtrNodeTestNullAllInputsTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestNullAllInputsTest>>(
                        TestFactoryImplVtable::<NodeTestNullAllInputsTest>::new_node_test_null_all_inputs_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl NodeTestNullAllInputsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_TEST_NULL_ALL_INPUTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestNullAllInputsTestVtable {
    pub destroy: unsafe fn(*mut NodeTestNullAllInputsTest),
    pub delete: unsafe fn(*mut NodeTestNullAllInputsTest),
    pub set_up: unsafe fn(*mut NodeTestNullAllInputsTest),
    pub tear_down: unsafe fn(*mut NodeTestNullAllInputsTest),
    pub test_body: unsafe fn(*mut NodeTestNullAllInputsTest),
    pub setup: unsafe fn(*mut NodeTestNullAllInputsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_NULL_ALL_INPUTS_TEST_VTABLE: rt::Const<(rt::VTable<NodeTestNullAllInputsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTestNullAllInputsTestVtable {
            destroy: NodeTestNullAllInputsTest::destroy,
            delete: |p0| unsafe {
                NodeTestNullAllInputsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NodeTestNullAllInputsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestAppendAndTrimTest {
    pub base: NodeTest,
}

impl NodeTestAppendAndTrimTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            graph = TFGraph::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let mut nodes: [*mut Node; 5] = [
            TFGraph::new_node_2(graph, OP0.p()),
            TFGraph::new_node_2(graph, OP0.p()),
            TFGraph::new_node_2(graph, OP0.p()),
            TFGraph::new_node_2(graph, OP0.p()),
            TFGraph::new_node_2(graph, OP0.p()),
        ];
        let max = arraysize_2!(nodes);
        let last = TFGraph::new_node_2(graph, OP0.p());
        for i in 0..max {
            Node::append_input(last, TFGraph::zone(graph), *(&raw mut nodes as *mut *mut Node).offset(i as isize));
            check_inputs_3(last, &raw mut nodes as *mut *mut Node, i + 1);
            for j in 0..max {
                if j <= i {
                    check_uses_2!(*(&raw mut nodes as *mut *mut Node).offset(j as isize), last);
                }
                if j > i {
                    check_uses_2!(*(&raw mut nodes as *mut *mut Node).offset(j as isize), 1usize as *mut Node);
                }
            }
            check_uses_2!(last, 1usize as *mut Node);
        }
        let mut i = max;
        while i >= 0 {
            {
                Node::trim_input_count(last, i);
                check_inputs_3(last, &raw mut nodes as *mut *mut Node, i);
                for j in 0..i {
                    if j < i {
                        check_uses_2!(*(&raw mut nodes as *mut *mut Node).offset(j as isize), last);
                    }
                    if j >= i {
                        check_uses_2!(*(&raw mut nodes as *mut *mut Node).offset(j as isize), 1usize as *mut Node);
                    }
                }
                check_uses_2!(last, 1usize as *mut Node);
            }
            i -= 1;
        }
    }
}

pub static NODE_TEST_APPEND_AND_TRIM_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_test_append_and_trim_test_test_info() {
    *NODE_TEST_APPEND_AND_TRIM_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrNodeTestAppendAndTrimTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"AppendAndTrim".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1043,
                    );
                    t_2.live()
                },
                get_type_id_node_test(),
                SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                    1043,
                ),
                SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                    1043,
                ),
                UniquePtrNodeTestAppendAndTrimTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<NodeTestAppendAndTrimTest>>(
                        TestFactoryImplVtable::<NodeTestAppendAndTrimTest>::new_node_test_append_and_trim_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl NodeTestAppendAndTrimTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodeTest::construct(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_TEST_APPEND_AND_TRIM_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeTest::destroy(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestAppendAndTrimTestVtable {
    pub destroy: unsafe fn(*mut NodeTestAppendAndTrimTest),
    pub delete: unsafe fn(*mut NodeTestAppendAndTrimTest),
    pub set_up: unsafe fn(*mut NodeTestAppendAndTrimTest),
    pub tear_down: unsafe fn(*mut NodeTestAppendAndTrimTest),
    pub test_body: unsafe fn(*mut NodeTestAppendAndTrimTest),
    pub setup: unsafe fn(*mut NodeTestAppendAndTrimTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_TEST_APPEND_AND_TRIM_TEST_VTABLE: rt::Const<(rt::VTable<NodeTestAppendAndTrimTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTestAppendAndTrimTestVtable {
            destroy: NodeTestAppendAndTrimTest::destroy,
            delete: |p0| unsafe {
                NodeTestAppendAndTrimTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NodeTestAppendAndTrimTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
