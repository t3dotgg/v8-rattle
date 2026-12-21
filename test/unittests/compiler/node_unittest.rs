// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/node-unittest.cc

use std::ptr;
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
use crate::lib::string::string;
use crate::lib::tuple::{tuple_1, tuple_2};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq};
use crate::src::base::macros::arraysize_2;
use crate::src::compiler::node::{InputsConstIterator, Node, NodeInputs, NodeUses, UsesConstIterator};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::test_::unittests::copies::lib::set::{eq, multiset};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    contains, elements_are_with_3_matchers, elements_are_with_4_matchers, elements_are_with_5_matchers,
    unordered_elements_are_with_2_matchers, unordered_elements_are_with_matcher,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_node_test;
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAreArrayMatcher, PredicateFormatterFromMatcher, elements_are_array_ptr, elements_are_with_2_matchers,
    elements_are_with_6_matchers, elements_are_with_matcher, expect_that, expect_that_2, expect_that_5,
    make_predicate_formatter_from_matcher, make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_eq_3,
    expect_eq_4, expect_eq_5, expect_false, expect_false_2, expect_true, expect_true_2,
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
pub struct NodeTest {
    pub base: TestWithZone,
}

rt::derives!(NodeTest, base: TestWithZone);

impl NodeTest {
    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_TEST_VTABLE));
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
    type_info: ptr::null(),
    slots: NodeTestVtable {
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

pub const OPCODE0: IrOpcodeValue = IrOpcodeValue::Start;

pub static OPCODE0_STATIC: rt::Const<IrOpcodeValue> = rt::Const::new(OPCODE0);

pub const OPCODE1: IrOpcodeValue = IrOpcodeValue::Loop;

pub const OPCODE2: IrOpcodeValue = IrOpcodeValue::Branch;

pub const OPCODE3: IrOpcodeValue = IrOpcodeValue::Switch;

pub static OP0: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_op0() {
    OP0.start().construct(
        OPCODE0 as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"Op0".p(),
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
    OP1.start().construct(
        OPCODE1 as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"Op1".p(),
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
    OP2.start().construct(
        OPCODE2 as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"Op2".p(),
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
    OP3.start().construct(
        OPCODE3 as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"Op3".p(),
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

rt::derives!(NodeTestNewTest, base: NodeTest);

impl NodeTestNewTest {
    pub unsafe fn test_body(&self) {
        let node = Node::make(self.zone(), 1, OP0.p(), 0, Ptr::null(), false);
        expect_eq_3!(
            Ptr::to(&mut 1),
            Ptr::to(&mut node.id()),
            c"1U",
            c"node->id()",
            c"../../test/unittests/compiler/node-unittest.cc",
            42
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut node.use_count()),
            i32,
            i32,
            c"0",
            c"node->UseCount()",
            c"../../test/unittests/compiler/node-unittest.cc",
            43
        );
        expect_true!(
            node.uses().empty(),
            c"../../test/unittests/compiler/node-unittest.cc",
            c"node->uses().empty()",
            44
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut node.input_count()),
            i32,
            i32,
            c"0",
            c"node->InputCount()",
            c"../../test/unittests/compiler/node-unittest.cc",
            45
        );
        expect_true!(
            node.inputs().empty(),
            c"../../test/unittests/compiler/node-unittest.cc",
            c"node->inputs().empty()",
            46
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Operator>, Ptr<Operator>, ()>(c"&kOp0".p(), c"node->op()".p(), Ptr::to(&mut OP0.p()), Ptr::to(&mut node.op())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".p(),
                        47,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(
            OPCODE0_STATIC.p(),
            Ptr::to(&mut node.opcode()),
            IrOpcodeValue,
            IrOpcodeValue,
            c"kOpcode0",
            c"node->opcode()",
            c"../../test/unittests/compiler/node-unittest.cc",
            48
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"New".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    40,
                ))
                .0,
            ),
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                40,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                40,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeTestNewTest>(
                    TestFactoryImpl::<NodeTestNewTest>::new_node_test_new_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodeTestNewTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_TEST_NEW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodeTestNewTestVtable {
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
pub struct NodeTestNewWithInputsTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestNewWithInputsTest, base: NodeTest);

impl NodeTestNewWithInputsTest {
    pub unsafe fn test_body(&self) {
        let mut n0 = Node::make(self.zone(), 0, OP0.p(), 0, Ptr::null(), false);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut n0.use_count()),
            i32,
            i32,
            c"0",
            c"n0->UseCount()",
            c"../../test/unittests/compiler/node-unittest.cc",
            54
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut n0.input_count()),
            i32,
            i32,
            c"0",
            c"n0->InputCount()",
            c"../../test/unittests/compiler/node-unittest.cc",
            55
        );
        let n1 = Node::make(self.zone(), 1, OP1.p(), 1, n0.p(), false);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut n0.use_count()),
            i32,
            i32,
            c"1",
            c"n0->UseCount()",
            c"../../test/unittests/compiler/node-unittest.cc",
            57
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(unordered_elements_are_with_matcher(n1)).call_2::<NodeUses, (), (), 1>(c"n0->uses()".p(), Ptr::to(&mut n0.uses())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".p(),
                        58,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut n1.use_count()),
            i32,
            i32,
            c"0",
            c"n1->UseCount()",
            c"../../test/unittests/compiler/node-unittest.cc",
            59
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut n1.input_count()),
            i32,
            i32,
            c"1",
            c"n1->InputCount()",
            c"../../test/unittests/compiler/node-unittest.cc",
            60
        );
        expect_eq_4!(
            n0.p(),
            Ptr::to(&mut n1.input_at(0)),
            c"n0",
            c"n1->InputAt(0)",
            c"../../test/unittests/compiler/node-unittest.cc",
            61
        );
        let mut n0_n1: [Ptr<Node>; 2] = [n0, n1];
        let n2 = Node::make(self.zone(), 2, OP2.p(), 2, n0_n1.p().cast(), false);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut n0.use_count()),
            i32,
            i32,
            c"2",
            c"n0->UseCount()",
            c"../../test/unittests/compiler/node-unittest.cc",
            64
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(unordered_elements_are_with_2_matchers(n1, n2)).call_2::<NodeUses, (), (), 2>(c"n0->uses()".p(), Ptr::to(&mut n0.uses())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".p(),
                        65,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(unordered_elements_are_with_matcher(n2)).call_2::<NodeUses, (), (), 1>(c"n1->uses()".p(), Ptr::to(&mut n1.uses())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".p(),
                        66,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut n2.input_count()),
            i32,
            i32,
            c"2",
            c"n2->InputCount()",
            c"../../test/unittests/compiler/node-unittest.cc",
            67
        );
        expect_eq_4!(
            n0.p(),
            Ptr::to(&mut n2.input_at(0)),
            c"n0",
            c"n2->InputAt(0)",
            c"../../test/unittests/compiler/node-unittest.cc",
            68
        );
        expect_eq_5!(
            n1.p(),
            Ptr::to(&mut n2.input_at(1)),
            c"n1",
            c"n2->InputAt(1)",
            c"../../test/unittests/compiler/node-unittest.cc",
            69
        );
    }
}

pub static NODE_TEST_NEW_WITH_INPUTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_new_with_inputs_test_test_info() {
    *NODE_TEST_NEW_WITH_INPUTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"NewWithInputs".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    52,
                ))
                .0,
            ),
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                52,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                52,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeTestNewWithInputsTest>(
                    TestFactoryImpl::<NodeTestNewWithInputsTest>::new_node_test_new_with_inputs_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodeTestNewWithInputsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_TEST_NEW_WITH_INPUTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: NodeTestNewWithInputsTestVtable {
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
pub struct NodeTestInputIteratorEmptyTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestInputIteratorEmptyTest, base: NodeTest);

impl NodeTestInputIteratorEmptyTest {
    pub unsafe fn test_body(&self) {
        let node = Node::make(self.zone(), 0, OP0.p(), 0, Ptr::null(), false);
        expect_eq_2!(
            Ptr::to(&mut node.inputs().begin()),
            Ptr::to(&mut node.inputs().end()),
            InputsConstIterator,
            InputsConstIterator,
            c"node->inputs().begin()",
            c"node->inputs().end()",
            c"../../test/unittests/compiler/node-unittest.cc",
            75
        );
    }
}

pub static NODE_TEST_INPUT_ITERATOR_EMPTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_input_iterator_empty_test_test_info() {
    *NODE_TEST_INPUT_ITERATOR_EMPTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"InputIteratorEmpty".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    73,
                ))
                .0,
            ),
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                73,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                73,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeTestInputIteratorEmptyTest>(
                    TestFactoryImpl::<NodeTestInputIteratorEmptyTest>::new_node_test_input_iterator_empty_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodeTestInputIteratorEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_TEST_INPUT_ITERATOR_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: NodeTestInputIteratorEmptyTestVtable {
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
pub struct NodeTestInputIteratorOneTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestInputIteratorOneTest, base: NodeTest);

impl NodeTestInputIteratorOneTest {
    pub unsafe fn test_body(&self) {
        let mut n0 = Node::make(self.zone(), 0, OP0.p(), 0, Ptr::null(), false);
        let n1 = Node::make(self.zone(), 1, OP1.p(), 1, n0.p(), false);
        rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1<Ptr<Node>>>(n0)).call_2::<NodeInputs, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>, 0>(c"n1->inputs()".p(), Ptr::to(&mut n1.inputs())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/node-unittest.cc".p(),
                    82,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static NODE_TEST_INPUT_ITERATOR_ONE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_input_iterator_one_test_test_info() {
    *NODE_TEST_INPUT_ITERATOR_ONE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"InputIteratorOne".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    79,
                ))
                .0,
            ),
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                79,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                79,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeTestInputIteratorOneTest>(
                    TestFactoryImpl::<NodeTestInputIteratorOneTest>::new_node_test_input_iterator_one_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodeTestInputIteratorOneTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_TEST_INPUT_ITERATOR_ONE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: NodeTestInputIteratorOneTestVtable {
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
pub struct NodeTestInputIteratorTwoTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestInputIteratorTwoTest, base: NodeTest);

impl NodeTestInputIteratorTwoTest {
    pub unsafe fn test_body(&self) {
        let mut n0 = Node::make(self.zone(), 0, OP0.p(), 0, Ptr::null(), false);
        let n1 = Node::make(self.zone(), 1, OP1.p(), 1, n0.p(), false);
        let mut n0_n1: [Ptr<Node>; 2] = [n0, n1];
        let n2 = Node::make(self.zone(), 2, OP2.p(), 2, n0_n1.p().cast(), false);
        expect_that_5!(
            Ptr::to(&mut n2.inputs()),
            elements_are_with_2_matchers::<_, tuple_2<Ptr<Node>, Ptr<Node>>>(n0, n1),
            NodeInputs,
            c"n2->inputs()",
            c"../../test/unittests/compiler/node-unittest.cc",
            91
        );
    }
}

pub static NODE_TEST_INPUT_ITERATOR_TWO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_input_iterator_two_test_test_info() {
    *NODE_TEST_INPUT_ITERATOR_TWO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"InputIteratorTwo".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    86,
                ))
                .0,
            ),
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                86,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                86,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeTestInputIteratorTwoTest>(
                    TestFactoryImpl::<NodeTestInputIteratorTwoTest>::new_node_test_input_iterator_two_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodeTestInputIteratorTwoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_TEST_INPUT_ITERATOR_TWO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: NodeTestInputIteratorTwoTestVtable {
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
pub struct NodeTestUseIteratorEmptyTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestUseIteratorEmptyTest, base: NodeTest);

impl NodeTestUseIteratorEmptyTest {
    pub unsafe fn test_body(&self) {
        let node = Node::make(self.zone(), 0, OP0.p(), 0, Ptr::null(), false);
        expect_eq_2!(
            Ptr::to(&mut node.uses().begin()),
            Ptr::to(&mut node.uses().end()),
            UsesConstIterator,
            UsesConstIterator,
            c"node->uses().begin()",
            c"node->uses().end()",
            c"../../test/unittests/compiler/node-unittest.cc",
            97
        );
    }
}

pub static NODE_TEST_USE_ITERATOR_EMPTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_use_iterator_empty_test_test_info() {
    *NODE_TEST_USE_ITERATOR_EMPTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"UseIteratorEmpty".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    95,
                ))
                .0,
            ),
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                95,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                95,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeTestUseIteratorEmptyTest>(
                    TestFactoryImpl::<NodeTestUseIteratorEmptyTest>::new_node_test_use_iterator_empty_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodeTestUseIteratorEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_TEST_USE_ITERATOR_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: NodeTestUseIteratorEmptyTestVtable {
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
pub struct NodeTestUseIteratorOneTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestUseIteratorOneTest, base: NodeTest);

impl NodeTestUseIteratorOneTest {
    pub unsafe fn test_body(&self) {
        let mut n0 = Node::make(self.zone(), 0, OP0.p(), 0, Ptr::null(), false);
        let n1 = Node::make(self.zone(), 1, OP1.p(), 1, n0.p(), false);
        rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1<Ptr<Node>>>(n1)).call_2::<NodeUses, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>, 0>(c"n0->uses()".p(), Ptr::to(&mut n0.uses())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/node-unittest.cc".p(),
                    104,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static NODE_TEST_USE_ITERATOR_ONE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_use_iterator_one_test_test_info() {
    *NODE_TEST_USE_ITERATOR_ONE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"UseIteratorOne".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    101,
                ))
                .0,
            ),
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                101,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                101,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeTestUseIteratorOneTest>(
                    TestFactoryImpl::<NodeTestUseIteratorOneTest>::new_node_test_use_iterator_one_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodeTestUseIteratorOneTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_TEST_USE_ITERATOR_ONE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: NodeTestUseIteratorOneTestVtable {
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
pub struct NodeTestUseIteratorTwoTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestUseIteratorTwoTest, base: NodeTest);

impl NodeTestUseIteratorTwoTest {
    pub unsafe fn test_body(&self) {
        let mut n0 = Node::make(self.zone(), 0, OP0.p(), 0, Ptr::null(), false);
        let n1 = Node::make(self.zone(), 1, OP1.p(), 1, n0.p(), false);
        let mut n0_n1: [Ptr<Node>; 2] = [n0, n1];
        let n2 = Node::make(self.zone(), 2, OP2.p(), 2, n0_n1.p().cast(), false);
        rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(unordered_elements_are_with_2_matchers(n1, n2)).call_2::<NodeUses, (), (), 2>(c"n0->uses()".p(), Ptr::to(&mut n0.uses())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/node-unittest.cc".p(),
                    113,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static NODE_TEST_USE_ITERATOR_TWO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_use_iterator_two_test_test_info() {
    *NODE_TEST_USE_ITERATOR_TWO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"UseIteratorTwo".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    108,
                ))
                .0,
            ),
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                108,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                108,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeTestUseIteratorTwoTest>(
                    TestFactoryImpl::<NodeTestUseIteratorTwoTest>::new_node_test_use_iterator_two_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodeTestUseIteratorTwoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_TEST_USE_ITERATOR_TWO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: NodeTestUseIteratorTwoTestVtable {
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
pub struct NodeTestOwnedByTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestOwnedByTest, base: NodeTest);

impl NodeTestOwnedByTest {
    pub unsafe fn test_body(&self) {
        let mut n0 = Node::make(self.zone(), 0, OP0.p(), 0, Ptr::null(), false);
        expect_false!(n0.owned_by(n0), c"../../test/unittests/compiler/node-unittest.cc", c"n0->OwnedBy(n0)", 119);
        let n1 = Node::make(self.zone(), 1, OP1.p(), 1, n0.p(), false);
        expect_false!(n0.owned_by(n0), c"../../test/unittests/compiler/node-unittest.cc", c"n0->OwnedBy(n0)", 121);
        expect_false!(n1.owned_by(n1), c"../../test/unittests/compiler/node-unittest.cc", c"n1->OwnedBy(n1)", 122);
        expect_true!(n0.owned_by(n1), c"../../test/unittests/compiler/node-unittest.cc", c"n0->OwnedBy(n1)", 123);
        let mut n0_n1: [Ptr<Node>; 2] = [n0, n1];
        let n2 = Node::make(self.zone(), 2, OP2.p(), 2, n0_n1.p().cast(), false);
        expect_false!(n0.owned_by(n0), c"../../test/unittests/compiler/node-unittest.cc", c"n0->OwnedBy(n0)", 126);
        expect_false!(n1.owned_by(n1), c"../../test/unittests/compiler/node-unittest.cc", c"n1->OwnedBy(n1)", 127);
        expect_false!(n2.owned_by(n2), c"../../test/unittests/compiler/node-unittest.cc", c"n2->OwnedBy(n2)", 128);
        expect_false!(n0.owned_by(n1), c"../../test/unittests/compiler/node-unittest.cc", c"n0->OwnedBy(n1)", 129);
        expect_false!(n0.owned_by(n2), c"../../test/unittests/compiler/node-unittest.cc", c"n0->OwnedBy(n2)", 130);
        expect_true!(n1.owned_by(n2), c"../../test/unittests/compiler/node-unittest.cc", c"n1->OwnedBy(n2)", 131);
        expect_true!(
            n0.owned_by_with_owner2(n1, n2),
            c"../../test/unittests/compiler/node-unittest.cc",
            c"n0->OwnedBy(n1, n2)",
            132
        );
        n2.replace_input(0, n2);
        expect_true!(n0.owned_by(n1), c"../../test/unittests/compiler/node-unittest.cc", c"n0->OwnedBy(n1)", 134);
        expect_true!(n1.owned_by(n2), c"../../test/unittests/compiler/node-unittest.cc", c"n1->OwnedBy(n2)", 135);
        n2.replace_input(1, n0);
        expect_false!(n0.owned_by(n1), c"../../test/unittests/compiler/node-unittest.cc", c"n0->OwnedBy(n1)", 137);
        expect_false_2!(n1.owned_by(n2), c"../../test/unittests/compiler/node-unittest.cc", c"n1->OwnedBy(n2)", 138);
    }
}

pub static NODE_TEST_OWNED_BY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_owned_by_test_test_info() {
    *NODE_TEST_OWNED_BY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"OwnedBy".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    117,
                ))
                .0,
            ),
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                117,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                117,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeTestOwnedByTest>(
                    TestFactoryImpl::<NodeTestOwnedByTest>::new_node_test_owned_by_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodeTestOwnedByTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_TEST_OWNED_BY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: NodeTestOwnedByTestVtable {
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
pub struct NodeTestReplaceUsesNoneTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestReplaceUsesNoneTest, base: NodeTest);

impl NodeTestReplaceUsesNoneTest {
    pub unsafe fn test_body(&self) {
        let mut n0 = Node::make(self.zone(), 0, OP0.p(), 0, Ptr::null(), false);
        let n1 = Node::make(self.zone(), 1, OP1.p(), 1, n0.p(), false);
        let mut n0_n1: [Ptr<Node>; 2] = [n0, n1];
        let n2 = Node::make(self.zone(), 2, OP2.p(), 2, n0_n1.p().cast(), false);
        let node = Node::make(self.zone(), 42, OP0.p(), 0, Ptr::null(), false);
        expect_true!(
            node.uses().empty(),
            c"../../test/unittests/compiler/node-unittest.cc",
            c"node->uses().empty()",
            148
        );
        node.replace_uses(n0);
        expect_true!(
            node.uses().empty(),
            c"../../test/unittests/compiler/node-unittest.cc",
            c"node->uses().empty()",
            150
        );
        node.replace_uses(n1);
        expect_true!(
            node.uses().empty(),
            c"../../test/unittests/compiler/node-unittest.cc",
            c"node->uses().empty()",
            152
        );
        node.replace_uses(n2);
        expect_true_2!(
            node.uses().empty(),
            c"../../test/unittests/compiler/node-unittest.cc",
            c"node->uses().empty()",
            154
        );
    }
}

pub static NODE_TEST_REPLACE_USES_NONE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_replace_uses_none_test_test_info() {
    *NODE_TEST_REPLACE_USES_NONE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ReplaceUsesNone".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    142,
                ))
                .0,
            ),
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                142,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                142,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeTestReplaceUsesNoneTest>(
                    TestFactoryImpl::<NodeTestReplaceUsesNoneTest>::new_node_test_replace_uses_none_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodeTestReplaceUsesNoneTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_TEST_REPLACE_USES_NONE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: NodeTestReplaceUsesNoneTestVtable {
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
pub struct NodeTestAppendInputTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestAppendInputTest, base: NodeTest);

impl NodeTestAppendInputTest {
    pub unsafe fn test_body(&self) {
        let mut n0 = Node::make(self.zone(), 0, OP0.p(), 0, Ptr::null(), false);
        let n1 = Node::make(self.zone(), 1, OP1.p(), 1, n0.p(), false);
        let node = Node::make(self.zone(), 12345, OP0.p(), 0, Ptr::null(), true);
        expect_true!(
            node.inputs().empty(),
            c"../../test/unittests/compiler/node-unittest.cc",
            c"node->inputs().empty()",
            162
        );
        node.append_input(self.zone(), n0);
        expect_false!(
            node.inputs().empty(),
            c"../../test/unittests/compiler/node-unittest.cc",
            c"node->inputs().empty()",
            164
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1<Ptr<Node>>>(n0)).call_2::<NodeInputs, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>, 0>(c"node->inputs()".p(), Ptr::to(&mut node.inputs())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".p(),
                        165,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        node.append_input(self.zone(), n1);
        expect_that_2!(
            Ptr::to(&mut node.inputs()),
            elements_are_with_2_matchers::<_, tuple_2<Ptr<Node>, Ptr<Node>>>(n0, n1),
            NodeInputs,
            c"node->inputs()",
            c"../../test/unittests/compiler/node-unittest.cc",
            167
        );
        node.append_input(self.zone(), n0);
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_3_matchers(n0, n1, n0)).call_2::<NodeInputs, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>, 3>(c"node->inputs()".p(), Ptr::to(&mut node.inputs())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".p(),
                        169,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        node.append_input(self.zone(), n0);
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_4_matchers(n0, n1, n0, n0)).call_2::<NodeInputs, Ptr<Node>, (), 0>(c"node->inputs()".p(), Ptr::to(&mut node.inputs())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".p(),
                        171,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        node.append_input(self.zone(), n1);
        expect_that_5!(
            Ptr::to(&mut node.inputs()),
            elements_are_with_5_matchers(n0, n1, n0, n0, n1),
            NodeInputs,
            c"node->inputs()",
            c"../../test/unittests/compiler/node-unittest.cc",
            173
        );
    }
}

pub static NODE_TEST_APPEND_INPUT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_append_input_test_test_info() {
    *NODE_TEST_APPEND_INPUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"AppendInput".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    158,
                ))
                .0,
            ),
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                158,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                158,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeTestAppendInputTest>(TestFactoryImpl::<
                    NodeTestAppendInputTest,
                >::new_node_test_append_input_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodeTestAppendInputTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_TEST_APPEND_INPUT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: NodeTestAppendInputTestVtable {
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
pub struct NodeTestTrimThenAppendTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestTrimThenAppendTest, base: NodeTest);

impl NodeTestTrimThenAppendTest {
    pub unsafe fn test_body(&self) {
        let n0 = Node::make(self.zone(), 0, OP0.p(), 0, Ptr::null(), false);
        let n1 = Node::make(self.zone(), 1, OP0.p(), 0, Ptr::null(), false);
        let n2 = Node::make(self.zone(), 2, OP0.p(), 0, Ptr::null(), false);
        let n3 = Node::make(self.zone(), 3, OP0.p(), 0, Ptr::null(), false);
        let n4 = Node::make(self.zone(), 4, OP0.p(), 0, Ptr::null(), false);
        let n5 = Node::make(self.zone(), 5, OP0.p(), 0, Ptr::null(), false);
        let n6 = Node::make(self.zone(), 6, OP0.p(), 0, Ptr::null(), false);
        let n7 = Node::make(self.zone(), 7, OP0.p(), 0, Ptr::null(), false);
        let n8 = Node::make(self.zone(), 8, OP0.p(), 0, Ptr::null(), false);
        let n9 = Node::make(self.zone(), 9, OP0.p(), 0, Ptr::null(), false);
        let node = Node::make(self.zone(), 12345, OP0.p(), 0, Ptr::null(), true);
        expect_true!(
            node.inputs().empty(),
            c"../../test/unittests/compiler/node-unittest.cc",
            c"node->inputs().empty()",
            190
        );
        node.append_input(self.zone(), n0);
        expect_false!(
            node.inputs().empty(),
            c"../../test/unittests/compiler/node-unittest.cc",
            c"node->inputs().empty()",
            193
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1<Ptr<Node>>>(n0)).call_2::<NodeInputs, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>, 0>(c"node->inputs()".p(), Ptr::to(&mut node.inputs())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".p(),
                        194,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        node.trim_input_count(0);
        expect_true!(
            node.inputs().empty(),
            c"../../test/unittests/compiler/node-unittest.cc",
            c"node->inputs().empty()",
            197
        );
        node.append_input(self.zone(), n1);
        expect_false!(
            node.inputs().empty(),
            c"../../test/unittests/compiler/node-unittest.cc",
            c"node->inputs().empty()",
            200
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1<Ptr<Node>>>(n1)).call_2::<NodeInputs, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>, 0>(c"node->inputs()".p(), Ptr::to(&mut node.inputs())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".p(),
                        201,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        node.append_input(self.zone(), n2);
        expect_false!(
            node.inputs().empty(),
            c"../../test/unittests/compiler/node-unittest.cc",
            c"node->inputs().empty()",
            204
        );
        expect_that_2!(
            Ptr::to(&mut node.inputs()),
            elements_are_with_2_matchers::<_, tuple_2<Ptr<Node>, Ptr<Node>>>(n1, n2),
            NodeInputs,
            c"node->inputs()",
            c"../../test/unittests/compiler/node-unittest.cc",
            205
        );
        node.trim_input_count(1);
        expect_false!(
            node.inputs().empty(),
            c"../../test/unittests/compiler/node-unittest.cc",
            c"node->inputs().empty()",
            208
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1<Ptr<Node>>>(n1)).call_2::<NodeInputs, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>, 0>(c"node->inputs()".p(), Ptr::to(&mut node.inputs())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".p(),
                        209,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        node.append_input(self.zone(), n3);
        expect_false!(
            node.inputs().empty(),
            c"../../test/unittests/compiler/node-unittest.cc",
            c"node->inputs().empty()",
            212
        );
        expect_that_2!(
            Ptr::to(&mut node.inputs()),
            elements_are_with_2_matchers::<_, tuple_2<Ptr<Node>, Ptr<Node>>>(n1, n3),
            NodeInputs,
            c"node->inputs()",
            c"../../test/unittests/compiler/node-unittest.cc",
            213
        );
        node.append_input(self.zone(), n4);
        expect_false!(
            node.inputs().empty(),
            c"../../test/unittests/compiler/node-unittest.cc",
            c"node->inputs().empty()",
            216
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_3_matchers(n1, n3, n4)).call_2::<NodeInputs, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>, 3>(c"node->inputs()".p(), Ptr::to(&mut node.inputs())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".p(),
                        217,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        node.append_input(self.zone(), n5);
        expect_false!(
            node.inputs().empty(),
            c"../../test/unittests/compiler/node-unittest.cc",
            c"node->inputs().empty()",
            220
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_4_matchers(n1, n3, n4, n5)).call_2::<NodeInputs, Ptr<Node>, (), 0>(c"node->inputs()".p(), Ptr::to(&mut node.inputs())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".p(),
                        221,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        node.append_input(self.zone(), n6);
        expect_false!(
            node.inputs().empty(),
            c"../../test/unittests/compiler/node-unittest.cc",
            c"node->inputs().empty()",
            224
        );
        expect_that_2!(
            Ptr::to(&mut node.inputs()),
            elements_are_with_5_matchers(n1, n3, n4, n5, n6),
            NodeInputs,
            c"node->inputs()",
            c"../../test/unittests/compiler/node-unittest.cc",
            225
        );
        node.append_input(self.zone(), n7);
        expect_false!(
            node.inputs().empty(),
            c"../../test/unittests/compiler/node-unittest.cc",
            c"node->inputs().empty()",
            228
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_6_matchers(n1, n3, n4, n5, n6, n7)).call_2::<NodeInputs, Ptr<Node>, (), 0>(c"node->inputs()".p(), Ptr::to(&mut node.inputs())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".p(),
                        229,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        node.trim_input_count(4);
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_4_matchers(n1, n3, n4, n5)).call_2::<NodeInputs, Ptr<Node>, (), 0>(c"node->inputs()".p(), Ptr::to(&mut node.inputs())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".p(),
                        232,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        node.append_input(self.zone(), n8);
        expect_false!(
            node.inputs().empty(),
            c"../../test/unittests/compiler/node-unittest.cc",
            c"node->inputs().empty()",
            235
        );
        expect_that_2!(
            Ptr::to(&mut node.inputs()),
            elements_are_with_5_matchers(n1, n3, n4, n5, n8),
            NodeInputs,
            c"node->inputs()",
            c"../../test/unittests/compiler/node-unittest.cc",
            236
        );
        node.append_input(self.zone(), n9);
        expect_false!(
            node.inputs().empty(),
            c"../../test/unittests/compiler/node-unittest.cc",
            c"node->inputs().empty()",
            239
        );
        rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_6_matchers(n1, n3, n4, n5, n8, n9)).call_2::<NodeInputs, Ptr<Node>, (), 0>(c"node->inputs()".p(), Ptr::to(&mut node.inputs())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/node-unittest.cc".p(),
                    240,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static NODE_TEST_TRIM_THEN_APPEND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_trim_then_append_test_test_info() {
    *NODE_TEST_TRIM_THEN_APPEND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TrimThenAppend".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    177,
                ))
                .0,
            ),
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                177,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                177,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeTestTrimThenAppendTest>(
                    TestFactoryImpl::<NodeTestTrimThenAppendTest>::new_node_test_trim_then_append_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodeTestTrimThenAppendTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_TEST_TRIM_THEN_APPEND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: NodeTestTrimThenAppendTestVtable {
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
pub struct NodeTestBigNodesTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestBigNodesTest, base: NodeTest);

impl NodeTestBigNodesTest {
    pub unsafe fn test_body(&self) {
        rt::local!(inputs, [Ptr<Node>; MAX_SIZE as usize]);
        let mut n0 = Node::make(self.zone(), 0, OP0.p(), 0, Ptr::null(), false);
        let n1 = Node::make(self.zone(), 1, OP1.p(), 1, n0.p(), false);
        for i in 0..MAX_SIZE {
            *inputs.cast::<Ptr<Node>>().offset(i as isize).m() = if (i & 1) != 0 { n0 } else { n1 };
        }
        let mut size: i32 = 13;
        while size <= MAX_SIZE {
            {
                let node = Node::make(self.zone(), 12345, OP0.p(), size, inputs.cast(), false);
                expect_eq!(
                    size.p(),
                    Ptr::to(&mut node.input_count()),
                    i32,
                    i32,
                    c"size",
                    c"node->InputCount()",
                    c"../../test/unittests/compiler/node-unittest.cc",
                    257
                );
                for i in 0..size {
                    expect_eq_5!(
                        inputs.cast::<Ptr<Node>>().offset(i as isize),
                        Ptr::to(&mut node.input_at(i)),
                        c"inputs[i]",
                        c"node->InputAt(i)",
                        c"../../test/unittests/compiler/node-unittest.cc",
                        260
                    );
                }
                expect_that!(
                    Ptr::to(&mut n0.uses()),
                    contains(node),
                    NodeUses,
                    c"n0->uses()",
                    c"../../test/unittests/compiler/node-unittest.cc",
                    263
                );
                expect_that!(
                    Ptr::to(&mut n1.uses()),
                    contains(node),
                    NodeUses,
                    c"n1->uses()",
                    c"../../test/unittests/compiler/node-unittest.cc",
                    264
                );
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::object!(
                        ElementsAreArrayMatcher<Ptr<Node>>,
                        t = elements_are_array_ptr::<Ptr<Node>>(inputs.cast(), size as usize)
                    );
                    rt::object!(
                        PredicateFormatterFromMatcher<ElementsAreArrayMatcher<Ptr<Node>>>,
                        t_2 = make_predicate_formatter_from_matcher_2::<ElementsAreArrayMatcher<Ptr<Node>>>(t)
                    );
                    t_2.call_2::<NodeInputs, (), (), 0>(
                        gtest_ar.p(),
                        c"node->inputs()".p(),
                        Ptr::to(&mut node.inputs()),
                    );
                }
                let _gtest_ar = rt::guard(gtest_ar.p());
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/node-unittest.cc".p(),
                            265,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            size = size.wrapping_add(9);
        }
    }
}

pub static NODE_TEST_BIG_NODES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_big_nodes_test_test_info() {
    *NODE_TEST_BIG_NODES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BigNodes".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    244,
                ))
                .0,
            ),
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                244,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                244,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeTestBigNodesTest>(
                    TestFactoryImpl::<NodeTestBigNodesTest>::new_node_test_big_nodes_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub const MAX_SIZE: i32 = 512;

impl NodeTestBigNodesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_TEST_BIG_NODES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: NodeTestBigNodesTestVtable {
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

macro_rules! none {
    () => {
        Ptr::new(1usize as *mut crate::src::compiler::node::Node)
    };
}
pub(crate) use none;

macro_rules! check_uses {
    ($node:expr, $a:expr) => {{
        let mut array: [Ptr<crate::src::compiler::node::Node>; 1] = [$a];
        let size: i32 = if array[0] != Ptr::new(1usize as *mut crate::src::compiler::node::Node) {
            rt::len(array.p()) as i32
        } else {
            0
        };
        crate::test_::unittests::compiler::node_unittest::check_use_chain($node, array.p().cast(), size);
    }};
    ($node:expr, $a:expr, $a_2:expr) => {{
        let mut array: [Ptr<crate::src::compiler::node::Node>; 2] = [$a, $a_2];
        let size: i32 = if array[0] != Ptr::new(1usize as *mut crate::src::compiler::node::Node) {
            rt::len(array.p()) as i32
        } else {
            0
        };
        crate::test_::unittests::compiler::node_unittest::check_use_chain($node, array.p().cast(), size);
    }};
}
pub(crate) use check_uses;

macro_rules! check_uses_2 {
    ($node:expr, $a:expr) => {
        let mut array: [Ptr<crate::src::compiler::node::Node>; 1] = [$a];
        let size: i32 = if array[0] != Ptr::new(1usize as *mut crate::src::compiler::node::Node) {
            rt::len(array.p()) as i32
        } else {
            0
        };
        crate::test_::unittests::compiler::node_unittest::check_use_chain($node, array.p().cast(), size);
    };
}
pub(crate) use check_uses_2;

macro_rules! check_uses_3 {
    ($node:expr, $a:expr) => {{
        let mut array: [Ptr<crate::src::compiler::node::Node>; 2] = [$a, $a];
        let size: i32 = if array[0] != Ptr::new(1usize as *mut crate::src::compiler::node::Node) {
            rt::len(array.p()) as i32
        } else {
            0
        };
        crate::test_::unittests::compiler::node_unittest::check_use_chain($node, array.p().cast(), size);
    }};
}
pub(crate) use check_uses_3;

pub unsafe fn check_use_chain(node: Ptr<Node>, uses: Ptr<Ptr<Node>>, use_count: i32) {
    // Check ownership.
    if use_count == 1 {
        check!(node.owned_by(*uses.add(0)), c"node->OwnedBy(uses[0])");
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
                check!(!node.owned_by(*uses.offset(i as isize)), c"!node->OwnedBy(uses[i])");
            }
        } else {
            // If all uses are the same, check that node is owned by that use.
            check!(node.owned_by(first_use), c"node->OwnedBy(first_use)");
        }
    }
    // Check the self-reported use count.
    check_eq!(use_count, node.use_count(), c"use_count == node->UseCount()");
    // Build the expectation set.
    rt::object!(expect_set = multiset::construct());
    for i in 0..use_count {
        expect_set.insert_copy(*uses.offset(i as isize));
    }
    {
        // Check that iterating over the uses gives the right counts.
        rt::object!(use_set = multiset::construct());
        let range = node.uses();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            use_set.insert_copy(use_);
            begin.inc();
        }
        check!(eq(expect_set, use_set), c"expect_set == use_set");
    }
    {
        // Check that iterating over the use edges gives the right counts,
        // input indices, from(), and to() pointers.
        rt::object!(use_set = multiset::construct());
        let range = node.use_edges();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let edge = begin.deref();
            check_eq!(node, edge.to(), c"node == edge.to()");
            check_eq!(node, edge.from().input_at(edge.index()), c"node == edge.from()->InputAt(edge.index())");
            use_set.insert(edge.from());
            begin.inc();
        }
        check!(eq(expect_set, use_set), c"expect_set == use_set");
    }
    // Check the use nodes actually have the node as inputs.
    let range = node.uses();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let use_ = begin.deref();
        let mut count: usize = 0;
        let range_2 = use_.inputs();
        let begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while begin_2.ne(end_2) {
            let input = begin_2.deref();
            if input == node {
                count = count.wrapping_add(1);
            }
            begin_2.inc();
        }
        check_eq!(count, expect_set.count(use_.p()), c"count == expect_set.count(use)");
        begin.inc();
    }
}

pub unsafe fn check_inputs_3(node: Ptr<Node>, inputs: Ptr<Ptr<Node>>, input_count: i32) {
    check_eq!(input_count, node.input_count(), c"input_count == node->InputCount()");
    // Check input_at().
    for i in 0..input_count {
        check_eq!(*inputs.offset(i as isize), node.input_at(i), c"inputs[i] == node->InputAt(i)");
    }
    // Check input iterator.
    let mut index: i32 = 0;
    let range = node.inputs();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let input = begin.deref();
        check_eq!(*inputs.offset(index as isize), input, c"inputs[index] == input");
        index = index.wrapping_add(1);
        begin.inc();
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
        let range_2 = input.uses();
        let begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while begin_2.ne(end_2) {
            let use_ = begin_2.deref();
            if use_ == node {
                found = true;
                break;
            }
            begin_2.inc();
        }
        check!(found, c"found");
        let mut count: i32 = 0;
        // Check use edge list.
        let range_3 = input.use_edges();
        let begin_3 = range_3.begin();
        let end_3 = range_3.end();
        while begin_3.ne(end_3) {
            let edge = begin_3.deref();
            if edge.from() == node && edge.to() == input && edge.index() == i {
                count = count.wrapping_add(1);
            }
            begin_3.inc();
        }
        check_eq!(1, count, c"1 == count");
    }
}

macro_rules! check_inputs {
    ($node:expr, $a:expr) => {{
        let mut array: [Ptr<crate::src::compiler::node::Node>; 1] = [$a];
        let size: i32 = if array[0] != Ptr::new(1usize as *mut crate::src::compiler::node::Node) {
            rt::len(array.p()) as i32
        } else {
            0
        };
        crate::test_::unittests::compiler::node_unittest::check_inputs_3($node, array.p().cast(), size);
    }};
    ($node:expr, $a:expr, $a_2:expr) => {{
        let mut array: [Ptr<crate::src::compiler::node::Node>; 2] = [$a, $a_2];
        let size: i32 = if array[0] != Ptr::new(1usize as *mut crate::src::compiler::node::Node) {
            rt::len(array.p()) as i32
        } else {
            0
        };
        crate::test_::unittests::compiler::node_unittest::check_inputs_3($node, array.p().cast(), size);
    }};
    ($node:expr, $a:expr, $a_2:expr, $a_3:expr, $a_4:expr) => {
        let mut array: [Ptr<crate::src::compiler::node::Node>; 4] = [$a, $a_2, $a_3, $a_4];
        let size: i32 = if array[0] != Ptr::new(1usize as *mut crate::src::compiler::node::Node) {
            rt::len(array.p()) as i32
        } else {
            0
        };
        crate::test_::unittests::compiler::node_unittest::check_inputs_3($node, array.p().cast(), size);
    };
    ($node:expr, $a:expr, $a_2:expr, $a_3:expr) => {{
        let mut array: [Ptr<crate::src::compiler::node::Node>; 3] = [$a, $a_2, $a_3];
        let size: i32 = if array[0] != Ptr::new(1usize as *mut crate::src::compiler::node::Node) {
            rt::len(array.p()) as i32
        } else {
            0
        };
        crate::test_::unittests::compiler::node_unittest::check_inputs_3($node, array.p().cast(), size);
    }};
}
pub(crate) use check_inputs;

macro_rules! check_inputs_2 {
    ($node:expr, $a:expr) => {{
        let mut array: [Ptr<crate::src::compiler::node::Node>; 2] = [$a, $a];
        let size: i32 = if array[0] != Ptr::new(1usize as *mut crate::src::compiler::node::Node) {
            rt::len(array.p()) as i32
        } else {
            0
        };
        crate::test_::unittests::compiler::node_unittest::check_inputs_3($node, array.p().cast(), size);
    }};
}
pub(crate) use check_inputs_2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTestNodeUseIteratorReplaceUsesTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestNodeUseIteratorReplaceUsesTest, base: NodeTest);

impl NodeTestNodeUseIteratorReplaceUsesTest {
    pub unsafe fn test_body(&self) {
        rt::local!(graph = TFGraph::construct(self.zone()));
        let n0 = graph.new_node_2(OP0.p());
        let n1 = graph.new_node_with_node(OP1.p(), n0);
        let n2 = graph.new_node_with_node(OP1.p(), n0);
        let n3 = graph.new_node_2(OP0.p());
        check_uses!(n0, n1, n2);
        check_inputs!(n1, n0);
        check_inputs!(n2, n0);
        n0.replace_uses(n3);
        check_uses!(n0, none!());
        check_uses!(n1, none!());
        check_uses!(n2, none!());
        check_uses!(n3, n1, n2);
        check_inputs!(n1, n3);
        let mut array: [Ptr<Node>; 1] = [n3];
        let size: i32 = if array[0] != Ptr::new(1usize as *mut Node) { rt::len(array.p()) as i32 } else { 0 };
        check_inputs_3(n2, array.p().cast(), size);
    }
}

pub static NODE_TEST_NODE_USE_ITERATOR_REPLACE_USES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_node_use_iterator_replace_uses_test_test_info() {
    *NODE_TEST_NODE_USE_ITERATOR_REPLACE_USES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"NodeUseIteratorReplaceUses".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/node-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 396)).0), get_type_id_node_test(), SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-unittest.cc".p(), 396), SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-unittest.cc".p(), 396), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNodeTestNodeUseIteratorReplaceUsesTest>(TestFactoryImpl::<NodeTestNodeUseIteratorReplaceUsesTest>::new_node_test_node_use_iterator_replace_uses_test())).0).release().cast())
    };
}

impl NodeTestNodeUseIteratorReplaceUsesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(NODE_TEST_NODE_USE_ITERATOR_REPLACE_USES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodeTestNodeUseIteratorReplaceUsesTestVtable {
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
pub struct NodeTestNodeUseIteratorReplaceUsesSelfTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestNodeUseIteratorReplaceUsesSelfTest, base: NodeTest);

impl NodeTestNodeUseIteratorReplaceUsesSelfTest {
    pub unsafe fn test_body(&self) {
        rt::local!(graph = TFGraph::construct(self.zone()));
        let n0 = graph.new_node_2(OP0.p());
        let n1 = graph.new_node_with_node(OP1.p(), n0);
        check_uses!(n0, n1);
        check_uses!(n1, none!());
        n1.replace_input(0, n1); // Create self-reference.
        check_uses!(n0, none!());
        check_uses!(n1, n1);
        let n2 = graph.new_node_2(OP0.p());
        n1.replace_uses(n2);
        check_uses!(n0, none!());
        check_uses!(n1, none!());
        check_uses_2!(n2, n1);
    }
}

pub static NODE_TEST_NODE_USE_ITERATOR_REPLACE_USES_SELF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_node_use_iterator_replace_uses_self_test_test_info() {
    *NODE_TEST_NODE_USE_ITERATOR_REPLACE_USES_SELF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"NodeUseIteratorReplaceUsesSelf".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/node-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 419)).0), get_type_id_node_test(), SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-unittest.cc".p(), 419), SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-unittest.cc".p(), 419), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNodeTestNodeUseIteratorReplaceUsesSelfTest>(TestFactoryImpl::<NodeTestNodeUseIteratorReplaceUsesSelfTest>::new_node_test_node_use_iterator_replace_uses_self_test())).0).release().cast())
    };
}

impl NodeTestNodeUseIteratorReplaceUsesSelfTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(NODE_TEST_NODE_USE_ITERATOR_REPLACE_USES_SELF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodeTestNodeUseIteratorReplaceUsesSelfTestVtable {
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
pub struct NodeTestReplaceInputTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestReplaceInputTest, base: NodeTest);

impl NodeTestReplaceInputTest {
    pub unsafe fn test_body(&self) {
        rt::local!(graph = TFGraph::construct(self.zone()));
        let n0 = graph.new_node_2(OP0.p());
        let n1 = graph.new_node_2(OP0.p());
        let n2 = graph.new_node_2(OP0.p());
        let n3 = graph.new_node_with_3_nodes(OP3.p(), n0, n1, n2);
        let n4 = graph.new_node_2(OP0.p());
        check_uses!(n0, n3);
        check_uses!(n1, n3);
        check_uses!(n2, n3);
        check_uses!(n3, none!());
        check_uses!(n4, none!());
        check_inputs!(n3, n0, n1, n2);
        n3.replace_input(1, n4);
        check_uses!(n1, none!());
        check_uses!(n4, n3);
        let mut array: [Ptr<Node>; 3] = [n0, n4, n2];
        let size: i32 = if array[0] != Ptr::new(1usize as *mut Node) { rt::len(array.p()) as i32 } else { 0 };
        check_inputs_3(n3, array.p().cast(), size);
    }
}

pub static NODE_TEST_REPLACE_INPUT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_replace_input_test_test_info() {
    *NODE_TEST_REPLACE_INPUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ReplaceInput".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    441,
                ))
                .0,
            ),
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                441,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                441,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeTestReplaceInputTest>(TestFactoryImpl::<
                    NodeTestReplaceInputTest,
                >::new_node_test_replace_input_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodeTestReplaceInputTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_TEST_REPLACE_INPUT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: NodeTestReplaceInputTestVtable {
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
pub struct NodeTestOwnedByGraphTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestOwnedByGraphTest, base: NodeTest);

impl NodeTestOwnedByGraphTest {
    pub unsafe fn test_body(&self) {
        rt::local!(graph = TFGraph::construct(self.zone()));
        let n0 = graph.new_node_2(OP0.p());
        let n1 = graph.new_node_2(OP0.p());
        check!(!n0.owned_by(n1), c"!n0->OwnedBy(n1)");
        check!(!n1.owned_by(n0), c"!n1->OwnedBy(n0)");
        let n2 = graph.new_node_with_node(OP1.p(), n0);
        check!(n0.owned_by(n2), c"n0->OwnedBy(n2)");
        check!(!n2.owned_by(n0), c"!n2->OwnedBy(n0)");
        let n3 = graph.new_node_with_node(OP1.p(), n0);
        check!(!n0.owned_by(n2), c"!n0->OwnedBy(n2)");
        check!(!n0.owned_by(n3), c"!n0->OwnedBy(n3)");
        check!(!n2.owned_by(n0), c"!n2->OwnedBy(n0)");
        check!(!n3.owned_by(n0), c"!n3->OwnedBy(n0)");
        let n0 = graph.new_node_2(OP0.p());
        let n1 = graph.new_node_with_node(OP1.p(), n0);
        check!(n0.owned_by(n1), c"n0->OwnedBy(n1)");
        check!(!n1.owned_by(n0), c"!n1->OwnedBy(n0)");
        let n2 = graph.new_node_with_node(OP1.p(), n0);
        check!(!n0.owned_by(n1), c"!n0->OwnedBy(n1)");
        check!(!n0.owned_by(n2), c"!n0->OwnedBy(n2)");
        check!(!n1.owned_by(n0), c"!n1->OwnedBy(n0)");
        check!(!n1.owned_by(n2), c"!n1->OwnedBy(n2)");
        check!(!n2.owned_by(n0), c"!n2->OwnedBy(n0)");
        check!(!n2.owned_by(n1), c"!n2->OwnedBy(n1)");
        let n3 = graph.new_node_2(OP0.p());
        n2.replace_input(0, n3);
        check!(n0.owned_by(n1), c"n0->OwnedBy(n1)");
        check!(!n1.owned_by(n0), c"!n1->OwnedBy(n0)");
        check!(!n1.owned_by(n0), c"!n1->OwnedBy(n0)");
        check!(!n1.owned_by(n2), c"!n1->OwnedBy(n2)");
        check!(!n2.owned_by(n0), c"!n2->OwnedBy(n0)");
        check!(!n2.owned_by(n1), c"!n2->OwnedBy(n1)");
        check!(n3.owned_by(n2), c"n3->OwnedBy(n2)");
        check!(!n2.owned_by(n3), c"!n2->OwnedBy(n3)");
    }
}

pub static NODE_TEST_OWNED_BY_GRAPH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_owned_by_graph_test_test_info() {
    *NODE_TEST_OWNED_BY_GRAPH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"OwnedByGraph".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    465,
                ))
                .0,
            ),
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                465,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                465,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeTestOwnedByGraphTest>(TestFactoryImpl::<
                    NodeTestOwnedByGraphTest,
                >::new_node_test_owned_by_graph_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodeTestOwnedByGraphTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_TEST_OWNED_BY_GRAPH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: NodeTestOwnedByGraphTestVtable {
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
pub struct NodeTestUsesTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestUsesTest, base: NodeTest);

impl NodeTestUsesTest {
    pub unsafe fn test_body(&self) {
        rt::local!(graph = TFGraph::construct(self.zone()));
        let n0 = graph.new_node_2(OP0.p());
        let n1 = graph.new_node_with_node(OP1.p(), n0);
        check_uses!(n0, n1);
        check_uses!(n1, none!());
        let n2 = graph.new_node_with_node(OP1.p(), n0);
        check_uses!(n0, n1, n2);
        check_uses!(n2, none!());
        let n3 = graph.new_node_with_node(OP1.p(), n0);
        {
            let mut array: [Ptr<Node>; 3] = [n1, n2, n3];
            let size: i32 = if array[0] != Ptr::new(1usize as *mut Node) { rt::len(array.p()) as i32 } else { 0 };
            check_use_chain(n0, array.p().cast(), size);
        }
        check_uses_2!(n3, none!());
    }
}

pub static NODE_TEST_USES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_uses_test_test_info() {
    *NODE_TEST_USES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Uses".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    513,
                ))
                .0,
            ),
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                513,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                513,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeTestUsesTest>(
                    TestFactoryImpl::<NodeTestUsesTest>::new_node_test_uses_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodeTestUsesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_TEST_USES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: NodeTestUsesTestVtable {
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
pub struct NodeTestInputsTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestInputsTest, base: NodeTest);

impl NodeTestInputsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(graph = TFGraph::construct(self.zone()));
        let n0 = graph.new_node_2(OP0.p());
        let n1 = graph.new_node_with_node(OP1.p(), n0);
        let n2 = graph.new_node_with_node(OP1.p(), n0);
        let n3 = graph.new_node_with_3_nodes(OP3.p(), n0, n1, n2);
        check_inputs!(n3, n0, n1, n2);
        let n4 = graph.new_node_with_3_nodes(OP3.p(), n0, n1, n2);
        n3.append_input(graph.zone(), n4);
        {
            let mut array: [Ptr<Node>; 4] = [n0, n1, n2, n4];
            let size: i32 = if array[0] != Ptr::new(1usize as *mut Node) { rt::len(array.p()) as i32 } else { 0 };
            check_inputs_3(n3, array.p().cast(), size);
        }
        check_uses!(n4, n3);
        n3.append_input(graph.zone(), n4);
        {
            let mut array: [Ptr<Node>; 5] = [n0, n1, n2, n4, n4];
            let size: i32 = if array[0] != Ptr::new(1usize as *mut Node) { rt::len(array.p()) as i32 } else { 0 };
            check_inputs_3(n3, array.p().cast(), size);
        }
        check_uses_3!(n4, n3);
        let n5 = graph.new_node_with_node(OP1.p(), n4);
        let mut array: [Ptr<Node>; 3] = [n3, n3, n5];
        let size: i32 = if array[0] != Ptr::new(1usize as *mut Node) { rt::len(array.p()) as i32 } else { 0 };
        check_use_chain(n4, array.p().cast(), size);
    }
}

pub static NODE_TEST_INPUTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_inputs_test_test_info() {
    *NODE_TEST_INPUTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Inputs".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    533,
                ))
                .0,
            ),
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                533,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                533,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeTestInputsTest>(
                    TestFactoryImpl::<NodeTestInputsTest>::new_node_test_inputs_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodeTestInputsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_TEST_INPUTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: NodeTestInputsTestVtable {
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
pub struct NodeTestInsertInputsTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestInsertInputsTest, base: NodeTest);

impl NodeTestInsertInputsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(graph = TFGraph::construct(self.zone()));
        let n0 = graph.new_node_2(OP0.p());
        let n1 = graph.new_node_with_node(OP1.p(), n0);
        let n2 = graph.new_node_with_node(OP1.p(), n0);
        {
            let node = graph.new_node_with_node(OP1.p(), n0);
            node.insert_inputs(graph.zone(), 0, 1);
            node.replace_input(0, n1);
            let mut array: [Ptr<Node>; 2] = [n1, n0];
            let size: i32 = if array[0] != Ptr::new(1usize as *mut Node) { rt::len(array.p()) as i32 } else { 0 };
            check_inputs_3(node, array.p().cast(), size);
        }
        {
            let node = graph.new_node_with_node(OP1.p(), n0);
            node.insert_inputs(graph.zone(), 0, 2);
            node.replace_input(0, node);
            node.replace_input(1, n2);
            let mut array: [Ptr<Node>; 3] = [node, n2, n0];
            let size: i32 = if array[0] != Ptr::new(1usize as *mut Node) { rt::len(array.p()) as i32 } else { 0 };
            check_inputs_3(node, array.p().cast(), size);
        }
        {
            let node = graph.new_node_with_3_nodes(OP3.p(), n0, n1, n2);
            node.insert_inputs(graph.zone(), 0, 1);
            node.replace_input(0, node);
            check_inputs!(node, node, n0, n1, n2);
        }
        {
            let node = graph.new_node_with_3_nodes(OP3.p(), n0, n1, n2);
            node.insert_inputs(graph.zone(), 1, 1);
            node.replace_input(1, node);
            check_inputs!(node, n0, node, n1, n2);
        }
        {
            let node = graph.new_node_with_3_nodes(OP3.p(), n0, n1, n2);
            node.insert_inputs(graph.zone(), 2, 1);
            node.replace_input(2, node);
            check_inputs!(node, n0, n1, node, n2);
        }
        {
            let node = graph.new_node_with_3_nodes(OP3.p(), n0, n1, n2);
            node.insert_inputs(graph.zone(), 2, 1);
            node.replace_input(2, node);
            check_inputs!(node, n0, n1, node, n2);
        }
        {
            let node = graph.new_node_with_3_nodes(OP3.p(), n0, n1, n2);
            node.insert_inputs(graph.zone(), 0, 4);
            node.replace_input(0, node);
            node.replace_input(1, node);
            node.replace_input(2, node);
            node.replace_input(3, node);
            let mut array: [Ptr<Node>; 7] = [node, node, node, node, n0, n1, n2];
            let size: i32 = if array[0] != Ptr::new(1usize as *mut Node) { rt::len(array.p()) as i32 } else { 0 };
            check_inputs_3(node, array.p().cast(), size);
        }
        {
            let node = graph.new_node_with_3_nodes(OP3.p(), n0, n1, n2);
            node.insert_inputs(graph.zone(), 1, 4);
            node.replace_input(1, node);
            node.replace_input(2, node);
            node.replace_input(3, node);
            node.replace_input(4, node);
            let mut array: [Ptr<Node>; 7] = [n0, node, node, node, node, n1, n2];
            let size: i32 = if array[0] != Ptr::new(1usize as *mut Node) { rt::len(array.p()) as i32 } else { 0 };
            check_inputs_3(node, array.p().cast(), size);
        }
        let node = graph.new_node_with_3_nodes(OP3.p(), n0, n1, n2);
        node.insert_inputs(graph.zone(), 2, 4);
        node.replace_input(2, node);
        node.replace_input(3, node);
        node.replace_input(4, node);
        node.replace_input(5, node);
        let mut array: [Ptr<Node>; 7] = [n0, n1, node, node, node, node, n2];
        let size: i32 = if array[0] != Ptr::new(1usize as *mut Node) { rt::len(array.p()) as i32 } else { 0 };
        check_inputs_3(node, array.p().cast(), size);
    }
}

pub static NODE_TEST_INSERT_INPUTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_insert_inputs_test_test_info() {
    *NODE_TEST_INSERT_INPUTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"InsertInputs".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    559,
                ))
                .0,
            ),
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                559,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                559,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeTestInsertInputsTest>(TestFactoryImpl::<
                    NodeTestInsertInputsTest,
                >::new_node_test_insert_inputs_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodeTestInsertInputsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_TEST_INSERT_INPUTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: NodeTestInsertInputsTestVtable {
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
pub struct NodeTestRemoveInputTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestRemoveInputTest, base: NodeTest);

impl NodeTestRemoveInputTest {
    pub unsafe fn test_body(&self) {
        rt::local!(graph = TFGraph::construct(self.zone()));
        let n0 = graph.new_node_2(OP0.p());
        let n1 = graph.new_node_with_node(OP1.p(), n0);
        let n2 = graph.new_node_with_2_nodes(OP2.p(), n0, n1);
        check_inputs!(n0, none!());
        check_inputs!(n1, n0);
        check_inputs!(n2, n0, n1);
        check_uses!(n0, n1, n2);
        n1.remove_input(0);
        check_inputs!(n1, none!());
        check_uses!(n0, n2);
        n2.remove_input(0);
        check_inputs!(n2, n1);
        check_uses!(n0, none!());
        check_uses!(n1, n2);
        n2.remove_input(0);
        check_inputs!(n2, none!());
        check_uses!(n0, none!());
        check_uses!(n1, none!());
        check_uses_2!(n2, none!());
    }
}

pub static NODE_TEST_REMOVE_INPUT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_remove_input_test_test_info() {
    *NODE_TEST_REMOVE_INPUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RemoveInput".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    632,
                ))
                .0,
            ),
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                632,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                632,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeTestRemoveInputTest>(TestFactoryImpl::<
                    NodeTestRemoveInputTest,
                >::new_node_test_remove_input_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodeTestRemoveInputTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_TEST_REMOVE_INPUT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: NodeTestRemoveInputTestVtable {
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
pub struct NodeTestAppendInputsAndIteratorTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestAppendInputsAndIteratorTest, base: NodeTest);

impl NodeTestAppendInputsAndIteratorTest {
    pub unsafe fn test_body(&self) {
        rt::local!(graph = TFGraph::construct(self.zone()));
        let n0 = graph.new_node_2(OP0.p());
        let n1 = graph.new_node_with_node(OP1.p(), n0);
        let n2 = graph.new_node_with_2_nodes(OP2.p(), n0, n1);
        check_inputs!(n0, none!());
        check_inputs!(n1, n0);
        check_inputs!(n2, n0, n1);
        check_uses!(n0, n1, n2);
        let n3 = graph.new_node_2(OP0.p());
        n2.append_input(graph.zone(), n3);
        check_inputs!(n2, n0, n1, n3);
        check_uses_2!(n3, n2);
    }
}

pub static NODE_TEST_APPEND_INPUTS_AND_ITERATOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_append_inputs_and_iterator_test_test_info() {
    *NODE_TEST_APPEND_INPUTS_AND_ITERATOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"AppendInputsAndIterator".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/node-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 660)).0), get_type_id_node_test(), SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-unittest.cc".p(), 660), SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-unittest.cc".p(), 660), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNodeTestAppendInputsAndIteratorTest>(TestFactoryImpl::<NodeTestAppendInputsAndIteratorTest>::new_node_test_append_inputs_and_iterator_test())).0).release().cast())
    };
}

impl NodeTestAppendInputsAndIteratorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_TEST_APPEND_INPUTS_AND_ITERATOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodeTestAppendInputsAndIteratorTestVtable {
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
pub struct NodeTestNullInputsSimpleTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestNullInputsSimpleTest, base: NodeTest);

impl NodeTestNullInputsSimpleTest {
    pub unsafe fn test_body(&self) {
        rt::local!(graph = TFGraph::construct(self.zone()));
        let n0 = graph.new_node_2(OP0.p());
        let n1 = graph.new_node_with_node(OP1.p(), n0);
        let n2 = graph.new_node_with_2_nodes(OP2.p(), n0, n1);
        check_inputs!(n0, none!());
        check_inputs!(n1, n0);
        check_inputs!(n2, n0, n1);
        check_uses!(n0, n1, n2);
        n2.replace_input(0, Ptr::null());
        check_inputs!(n2, Ptr::null(), n1);
        check_uses!(n0, n1);
        n2.replace_input(1, Ptr::null());
        check_inputs_2!(n2, Ptr::null());
        check_uses_2!(n1, none!());
    }
}

pub static NODE_TEST_NULL_INPUTS_SIMPLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_null_inputs_simple_test_test_info() {
    *NODE_TEST_NULL_INPUTS_SIMPLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"NullInputsSimple".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    680,
                ))
                .0,
            ),
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                680,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                680,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeTestNullInputsSimpleTest>(
                    TestFactoryImpl::<NodeTestNullInputsSimpleTest>::new_node_test_null_inputs_simple_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodeTestNullInputsSimpleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_TEST_NULL_INPUTS_SIMPLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: NodeTestNullInputsSimpleTestVtable {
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
pub struct NodeTestNullInputsAppendedTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestNullInputsAppendedTest, base: NodeTest);

impl NodeTestNullInputsAppendedTest {
    pub unsafe fn test_body(&self) {
        rt::local!(graph = TFGraph::construct(self.zone()));
        let n0 = graph.new_node_2(OP0.p());
        let n1 = graph.new_node_with_node(OP1.p(), n0);
        let n2 = graph.new_node_with_node(OP1.p(), n0);
        let n3 = graph.new_node_with_node(OP1.p(), n0);
        n3.append_input(graph.zone(), n1);
        n3.append_input(graph.zone(), n2);
        check_inputs!(n3, n0, n1, n2);
        {
            let mut array: [Ptr<Node>; 3] = [n1, n2, n3];
            let size: i32 = if array[0] != Ptr::new(1usize as *mut Node) { rt::len(array.p()) as i32 } else { 0 };
            check_use_chain(n0, array.p().cast(), size);
        }
        check_uses!(n1, n3);
        check_uses!(n2, n3);
        n3.replace_input(1, Ptr::null());
        check_uses!(n1, none!());
        let mut array: [Ptr<Node>; 3] = [n0, Ptr::null(), n2];
        let size: i32 = if array[0] != Ptr::new(1usize as *mut Node) { rt::len(array.p()) as i32 } else { 0 };
        check_inputs_3(n3, array.p().cast(), size);
    }
}

pub static NODE_TEST_NULL_INPUTS_APPENDED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_null_inputs_appended_test_test_info() {
    *NODE_TEST_NULL_INPUTS_APPENDED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"NullInputsAppended".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    705,
                ))
                .0,
            ),
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                705,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                705,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeTestNullInputsAppendedTest>(
                    TestFactoryImpl::<NodeTestNullInputsAppendedTest>::new_node_test_null_inputs_appended_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodeTestNullInputsAppendedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_TEST_NULL_INPUTS_APPENDED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: NodeTestNullInputsAppendedTestVtable {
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
pub struct NodeTestReplaceUsesFromAppendedInputsTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestReplaceUsesFromAppendedInputsTest, base: NodeTest);

impl NodeTestReplaceUsesFromAppendedInputsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(graph = TFGraph::construct(self.zone()));
        let n0 = graph.new_node_2(OP0.p());
        let n1 = graph.new_node_with_node(OP1.p(), n0);
        let n2 = graph.new_node_with_node(OP1.p(), n0);
        let n3 = graph.new_node_2(OP0.p());
        check_inputs!(n2, n0);
        n2.append_input(graph.zone(), n1);
        check_inputs!(n2, n0, n1);
        check_uses!(n1, n2);
        n2.append_input(graph.zone(), n0);
        {
            let mut array: [Ptr<Node>; 3] = [n0, n1, n0];
            let size: i32 = if array[0] != Ptr::new(1usize as *mut Node) { rt::len(array.p()) as i32 } else { 0 };
            check_inputs_3(n2, array.p().cast(), size);
        }
        check_uses!(n1, n2);
        {
            let mut array: [Ptr<Node>; 3] = [n2, n1, n2];
            let size: i32 = if array[0] != Ptr::new(1usize as *mut Node) { rt::len(array.p()) as i32 } else { 0 };
            check_use_chain(n0, array.p().cast(), size);
        }
        n0.replace_uses(n3);
        check_uses!(n0, none!());
        {
            let mut array: [Ptr<Node>; 3] = [n3, n1, n3];
            let size: i32 = if array[0] != Ptr::new(1usize as *mut Node) { rt::len(array.p()) as i32 } else { 0 };
            check_inputs_3(n2, array.p().cast(), size);
        }
        let mut array: [Ptr<Node>; 3] = [n2, n1, n2];
        let size: i32 = if array[0] != Ptr::new(1usize as *mut Node) { rt::len(array.p()) as i32 } else { 0 };
        check_use_chain(n3, array.p().cast(), size);
    }
}

pub static NODE_TEST_REPLACE_USES_FROM_APPENDED_INPUTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_replace_uses_from_appended_inputs_test_test_info() {
    *NODE_TEST_REPLACE_USES_FROM_APPENDED_INPUTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReplaceUsesFromAppendedInputs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/node-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 726)).0), get_type_id_node_test(), SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-unittest.cc".p(), 726), SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-unittest.cc".p(), 726), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNodeTestReplaceUsesFromAppendedInputsTest>(TestFactoryImpl::<NodeTestReplaceUsesFromAppendedInputsTest>::new_node_test_replace_uses_from_appended_inputs_test())).0).release().cast())
    };
}

impl NodeTestReplaceUsesFromAppendedInputsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(NODE_TEST_REPLACE_USES_FROM_APPENDED_INPUTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodeTestReplaceUsesFromAppendedInputsTestVtable {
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
pub struct NodeTestReplaceInputMultipleUsesTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestReplaceInputMultipleUsesTest, base: NodeTest);

impl NodeTestReplaceInputMultipleUsesTest {
    pub unsafe fn test_body(&self) {
        rt::local!(graph = TFGraph::construct(self.zone()));
        let n0 = graph.new_node_2(OP0.p());
        let n1 = graph.new_node_2(OP0.p());
        let n2 = graph.new_node_with_node(OP1.p(), n0);
        n2.replace_input(0, n1);
        check_eq!(0, n0.use_count(), c"0 == n0->UseCount()");
        check_eq!(1, n1.use_count(), c"1 == n1->UseCount()");
        let n3 = graph.new_node_with_node(OP1.p(), n0);
        n3.replace_input(0, n1);
        check_eq!(0, n0.use_count(), c"0 == n0->UseCount()");
        check_eq!(2, n1.use_count(), c"2 == n1->UseCount()");
    }
}

pub static NODE_TEST_REPLACE_INPUT_MULTIPLE_USES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_replace_input_multiple_uses_test_test_info() {
    *NODE_TEST_REPLACE_INPUT_MULTIPLE_USES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReplaceInputMultipleUses".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/node-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 752)).0), get_type_id_node_test(), SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-unittest.cc".p(), 752), SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-unittest.cc".p(), 752), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNodeTestReplaceInputMultipleUsesTest>(TestFactoryImpl::<NodeTestReplaceInputMultipleUsesTest>::new_node_test_replace_input_multiple_uses_test())).0).release().cast())
    };
}

impl NodeTestReplaceInputMultipleUsesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(NODE_TEST_REPLACE_INPUT_MULTIPLE_USES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodeTestReplaceInputMultipleUsesTestVtable {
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
pub struct NodeTestTrimInputCountInlineTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestTrimInputCountInlineTest, base: NodeTest);

impl NodeTestTrimInputCountInlineTest {
    pub unsafe fn test_body(&self) {
        rt::local!(graph = TFGraph::construct(self.zone()));
        {
            let n0 = graph.new_node_2(OP0.p());
            let n1 = graph.new_node_with_node(OP1.p(), n0);
            n1.trim_input_count(1);
            check_inputs!(n1, n0);
            check_uses_2!(n0, n1);
        }
        {
            let n0 = graph.new_node_2(OP0.p());
            let n1 = graph.new_node_with_node(OP1.p(), n0);
            n1.trim_input_count(0);
            check_inputs!(n1, none!());
            check_uses_2!(n0, none!());
        }
        {
            let n0 = graph.new_node_2(OP0.p());
            let n1 = graph.new_node_2(OP0.p());
            let n2 = graph.new_node_with_2_nodes(OP2.p(), n0, n1);
            n2.trim_input_count(2);
            check_inputs!(n2, n0, n1);
            check_uses!(n0, n2);
            check_uses_2!(n1, n2);
        }
        {
            let n0 = graph.new_node_2(OP0.p());
            let n1 = graph.new_node_2(OP0.p());
            let n2 = graph.new_node_with_2_nodes(OP2.p(), n0, n1);
            n2.trim_input_count(1);
            check_inputs!(n2, n0);
            check_uses!(n0, n2);
            check_uses_2!(n1, none!());
        }
        {
            let n0 = graph.new_node_2(OP0.p());
            let n1 = graph.new_node_2(OP0.p());
            let n2 = graph.new_node_with_2_nodes(OP2.p(), n0, n1);
            n2.trim_input_count(0);
            check_inputs!(n2, none!());
            check_uses!(n0, none!());
            check_uses_2!(n1, none!());
        }
        {
            let n0 = graph.new_node_2(OP0.p());
            let n2 = graph.new_node_with_2_nodes(OP2.p(), n0, n0);
            n2.trim_input_count(1);
            check_inputs!(n2, n0);
            check_uses_2!(n0, n2);
        }
        let n0 = graph.new_node_2(OP0.p());
        let n2 = graph.new_node_with_2_nodes(OP2.p(), n0, n0);
        n2.trim_input_count(0);
        check_inputs!(n2, none!());
        check_uses_2!(n0, none!());
    }
}

pub static NODE_TEST_TRIM_INPUT_COUNT_INLINE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_trim_input_count_inline_test_test_info() {
    *NODE_TEST_TRIM_INPUT_COUNT_INLINE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TrimInputCountInline".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    768,
                ))
                .0,
            ),
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                768,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                768,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeTestTrimInputCountInlineTest>(
                    TestFactoryImpl::<NodeTestTrimInputCountInlineTest>::new_node_test_trim_input_count_inline_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodeTestTrimInputCountInlineTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_TEST_TRIM_INPUT_COUNT_INLINE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodeTestTrimInputCountInlineTestVtable {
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
pub struct NodeTestTrimInputCountOutOfLine1Test {
    pub base: NodeTest,
}

rt::derives!(NodeTestTrimInputCountOutOfLine1Test, base: NodeTest);

impl NodeTestTrimInputCountOutOfLine1Test {
    pub unsafe fn test_body(&self) {
        rt::local!(graph = TFGraph::construct(self.zone()));
        {
            let n0 = graph.new_node_2(OP0.p());
            let n1 = graph.new_node_2(OP0.p());
            n1.append_input(graph.zone(), n0);
            check_inputs!(n1, n0);
            check_uses!(n0, n1);
            n1.trim_input_count(1);
            check_inputs!(n1, n0);
            check_uses_2!(n0, n1);
        }
        let n0 = graph.new_node_2(OP0.p());
        let n1 = graph.new_node_2(OP0.p());
        n1.append_input(graph.zone(), n0);
        check_eq!(1, n1.input_count(), c"1 == n1->InputCount()");
        n1.trim_input_count(0);
        check_eq!(0, n1.input_count(), c"0 == n1->InputCount()");
        check_eq!(0, n0.use_count(), c"0 == n0->UseCount()");
        {
            let n0 = graph.new_node_2(OP0.p());
            let n1 = graph.new_node_2(OP0.p());
            let n2 = graph.new_node_2(OP0.p());
            n2.append_input(graph.zone(), n0);
            n2.append_input(graph.zone(), n1);
            check_inputs!(n2, n0, n1);
            n2.trim_input_count(2);
            check_inputs!(n2, n0, n1);
            check_uses!(n0, n2);
            check_uses!(n1, n2);
            check_uses_2!(n2, none!());
        }
        {
            let n0 = graph.new_node_2(OP0.p());
            let n1 = graph.new_node_2(OP0.p());
            let n2 = graph.new_node_2(OP0.p());
            n2.append_input(graph.zone(), n0);
            n2.append_input(graph.zone(), n1);
            check_inputs!(n2, n0, n1);
            n2.trim_input_count(1);
            check_inputs!(n2, n0);
            check_uses!(n0, n2);
            check_uses!(n1, none!());
            check_uses_2!(n2, none!());
        }
        {
            let n0 = graph.new_node_2(OP0.p());
            let n1 = graph.new_node_2(OP0.p());
            let n2 = graph.new_node_2(OP0.p());
            n2.append_input(graph.zone(), n0);
            n2.append_input(graph.zone(), n1);
            check_inputs!(n2, n0, n1);
            n2.trim_input_count(0);
            check_inputs!(n2, none!());
            check_uses!(n0, none!());
            check_uses!(n1, none!());
            check_uses_2!(n2, none!());
        }
        {
            let n0 = graph.new_node_2(OP0.p());
            let n2 = graph.new_node_2(OP0.p());
            n2.append_input(graph.zone(), n0);
            n2.append_input(graph.zone(), n0);
            check_inputs_2!(n2, n0);
            check_uses_3!(n0, n2);
            n2.trim_input_count(1);
            check_inputs!(n2, n0);
            check_uses_2!(n0, n2);
        }
        let n0 = graph.new_node_2(OP0.p());
        let n2 = graph.new_node_2(OP0.p());
        n2.append_input(graph.zone(), n0);
        n2.append_input(graph.zone(), n0);
        check_inputs_2!(n2, n0);
        check_uses_3!(n0, n2);
        n2.trim_input_count(0);
        check_inputs!(n2, none!());
        check_uses_2!(n0, none!());
    }
}

pub static NODE_TEST_TRIM_INPUT_COUNT_OUT_OF_LINE1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_trim_input_count_out_of_line1_test_test_info() {
    *NODE_TEST_TRIM_INPUT_COUNT_OUT_OF_LINE1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"TrimInputCountOutOfLine1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/node-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 834)).0), get_type_id_node_test(), SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-unittest.cc".p(), 834), SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-unittest.cc".p(), 834), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNodeTestTrimInputCountOutOfLine1Test>(TestFactoryImpl::<NodeTestTrimInputCountOutOfLine1Test>::new_node_test_trim_input_count_out_of_line1_test())).0).release().cast())
    };
}

impl NodeTestTrimInputCountOutOfLine1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(NODE_TEST_TRIM_INPUT_COUNT_OUT_OF_LINE1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodeTestTrimInputCountOutOfLine1TestVtable {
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
pub struct NodeTestTrimInputCountOutOfLine2Test {
    pub base: NodeTest,
}

rt::derives!(NodeTestTrimInputCountOutOfLine2Test, base: NodeTest);

impl NodeTestTrimInputCountOutOfLine2Test {
    pub unsafe fn test_body(&self) {
        rt::local!(graph = TFGraph::construct(self.zone()));
        {
            let n0 = graph.new_node_2(OP0.p());
            let n1 = graph.new_node_2(OP0.p());
            let n2 = graph.new_node_with_node(OP1.p(), n0);
            n2.append_input(graph.zone(), n1);
            check_inputs!(n2, n0, n1);
            n2.trim_input_count(2);
            check_inputs!(n2, n0, n1);
            check_uses!(n0, n2);
            check_uses!(n1, n2);
            check_uses_2!(n2, none!());
        }
        {
            let n0 = graph.new_node_2(OP0.p());
            let n1 = graph.new_node_2(OP0.p());
            let n2 = graph.new_node_with_node(OP1.p(), n0);
            n2.append_input(graph.zone(), n1);
            check_inputs!(n2, n0, n1);
            n2.trim_input_count(1);
            check_inputs!(n2, n0);
            check_uses!(n0, n2);
            check_uses!(n1, none!());
            check_uses_2!(n2, none!());
        }
        {
            let n0 = graph.new_node_2(OP0.p());
            let n1 = graph.new_node_2(OP0.p());
            let n2 = graph.new_node_with_node(OP1.p(), n0);
            n2.append_input(graph.zone(), n1);
            check_inputs!(n2, n0, n1);
            n2.trim_input_count(0);
            check_inputs!(n2, none!());
            check_uses!(n0, none!());
            check_uses!(n1, none!());
            check_uses_2!(n2, none!());
        }
        {
            let n0 = graph.new_node_2(OP0.p());
            let n2 = graph.new_node_with_node(OP1.p(), n0);
            n2.append_input(graph.zone(), n0);
            check_inputs_2!(n2, n0);
            check_uses_3!(n0, n2);
            n2.trim_input_count(1);
            check_inputs!(n2, n0);
            check_uses!(n0, n2);
            check_uses_2!(n2, none!());
        }
        let n0 = graph.new_node_2(OP0.p());
        let n2 = graph.new_node_with_node(OP1.p(), n0);
        n2.append_input(graph.zone(), n0);
        check_eq!(2, n2.input_count(), c"2 == n2->InputCount()");
        check_eq!(2, n0.use_count(), c"2 == n0->UseCount()");
        n2.trim_input_count(0);
        check_eq!(0, n2.input_count(), c"0 == n2->InputCount()");
        check_eq!(0, n0.use_count(), c"0 == n0->UseCount()");
        check_eq!(0, n2.use_count(), c"0 == n2->UseCount()");
    }
}

pub static NODE_TEST_TRIM_INPUT_COUNT_OUT_OF_LINE2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_trim_input_count_out_of_line2_test_test_info() {
    *NODE_TEST_TRIM_INPUT_COUNT_OUT_OF_LINE2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"TrimInputCountOutOfLine2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/node-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 926)).0), get_type_id_node_test(), SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-unittest.cc".p(), 926), SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-unittest.cc".p(), 926), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNodeTestTrimInputCountOutOfLine2Test>(TestFactoryImpl::<NodeTestTrimInputCountOutOfLine2Test>::new_node_test_trim_input_count_out_of_line2_test())).0).release().cast())
    };
}

impl NodeTestTrimInputCountOutOfLine2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(NODE_TEST_TRIM_INPUT_COUNT_OUT_OF_LINE2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodeTestTrimInputCountOutOfLine2TestVtable {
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
pub struct NodeTestNullAllInputsTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestNullAllInputsTest, base: NodeTest);

impl NodeTestNullAllInputsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(graph = TFGraph::construct(self.zone()));
        for i in 0..2i32 {
            let n0 = graph.new_node_2(OP0.p());
            let n1 = graph.new_node_with_node(OP1.p(), n0);
            let n2: Ptr<Node>;
            if i == 0 {
                n2 = graph.new_node_with_2_nodes(OP2.p(), n0, n1);
                let mut array: [Ptr<Node>; 2] = [n0, n1];
                let size: i32 = if array[0] != Ptr::new(1usize as *mut Node) { rt::len(array.p()) as i32 } else { 0 };
                check_inputs_3(n2, array.p().cast(), size);
            } else {
                n2 = graph.new_node_with_node(OP1.p(), n0);
                check_inputs!(n2, n0);
                n2.append_input(graph.zone(), n1); // with out-of-line input.
                let mut array: [Ptr<Node>; 2] = [n0, n1];
                let size: i32 = if array[0] != Ptr::new(1usize as *mut Node) { rt::len(array.p()) as i32 } else { 0 };
                check_inputs_3(n2, array.p().cast(), size);
            }
            n0.null_all_inputs();
            check_inputs!(n0, none!());
            check_uses!(n0, n1, n2);
            n1.null_all_inputs();
            check_inputs!(n1, Ptr::null());
            check_inputs!(n2, n0, n1);
            check_uses!(n0, n2);
            n2.null_all_inputs();
            check_inputs!(n1, Ptr::null());
            check_inputs_2!(n2, Ptr::null());
            check_uses_2!(n0, none!());
        }
        let n0 = graph.new_node_2(OP0.p());
        let n1 = graph.new_node_with_node(OP1.p(), n0);
        n1.replace_input(0, n1); // self-reference.
        check_inputs!(n0, none!());
        check_inputs!(n1, n1);
        check_uses!(n0, none!());
        check_uses!(n1, n1);
        n1.null_all_inputs();
        check_inputs!(n0, none!());
        check_inputs!(n1, Ptr::null());
        check_uses!(n0, none!());
        check_uses_2!(n1, none!());
    }
}

pub static NODE_TEST_NULL_ALL_INPUTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_null_all_inputs_test_test_info() {
    *NODE_TEST_NULL_ALL_INPUTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"NullAllInputs".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    993,
                ))
                .0,
            ),
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                993,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                993,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeTestNullAllInputsTest>(
                    TestFactoryImpl::<NodeTestNullAllInputsTest>::new_node_test_null_all_inputs_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodeTestNullAllInputsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_TEST_NULL_ALL_INPUTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: NodeTestNullAllInputsTestVtable {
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
pub struct NodeTestAppendAndTrimTest {
    pub base: NodeTest,
}

rt::derives!(NodeTestAppendAndTrimTest, base: NodeTest);

impl NodeTestAppendAndTrimTest {
    pub unsafe fn test_body(&self) {
        rt::local!(graph = TFGraph::construct(self.zone()));
        let mut nodes: [Ptr<Node>; 5] = [
            graph.new_node_2(OP0.p()),
            graph.new_node_2(OP0.p()),
            graph.new_node_2(OP0.p()),
            graph.new_node_2(OP0.p()),
            graph.new_node_2(OP0.p()),
        ];
        let max = arraysize_2!(nodes);
        let last = graph.new_node_2(OP0.p());
        for i in 0..max {
            last.append_input(graph.zone(), *nodes.p().cast::<Ptr<Node>>().offset(i as isize));
            check_inputs_3(last, nodes.p().cast(), i + 1);
            for j in 0..max {
                if j <= i {
                    check_uses_2!(*nodes.p().cast::<Ptr<Node>>().offset(j as isize), last);
                }
                if j > i {
                    check_uses_2!(*nodes.p().cast::<Ptr<Node>>().offset(j as isize), none!());
                }
            }
            check_uses_2!(last, none!());
        }
        let mut i = max;
        while i >= 0 {
            {
                last.trim_input_count(i);
                check_inputs_3(last, nodes.p().cast(), i);
                for j in 0..i {
                    if j < i {
                        check_uses_2!(*nodes.p().cast::<Ptr<Node>>().offset(j as isize), last);
                    }
                    if j >= i {
                        check_uses_2!(*nodes.p().cast::<Ptr<Node>>().offset(j as isize), none!());
                    }
                }
                check_uses_2!(last, none!());
            }
            i -= 1;
        }
    }
}

pub static NODE_TEST_APPEND_AND_TRIM_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_test_append_and_trim_test_test_info() {
    *NODE_TEST_APPEND_AND_TRIM_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"AppendAndTrim".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1043,
                ))
                .0,
            ),
            get_type_id_node_test(),
            SuiteApiResolver::<NodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                1043,
            ),
            SuiteApiResolver::<NodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-unittest.cc".p(),
                1043,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeTestAppendAndTrimTest>(
                    TestFactoryImpl::<NodeTestAppendAndTrimTest>::new_node_test_append_and_trim_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodeTestAppendAndTrimTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_TEST_APPEND_AND_TRIM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodeTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: NodeTestAppendAndTrimTestVtable {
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
