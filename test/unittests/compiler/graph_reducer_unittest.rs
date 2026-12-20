// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/graph-reducer-unittest.cc, test/unittests/compiler/graph-reducer-unittest.h

use crate::lib::functional::{__policy_storage, function, function_111, function_3};
use crate::lib::memory::{
    UniquePtrAdvancedReducerTestReplaceTest, UniquePtrAdvancedReducerTestReplaceWithValueControlUse1Test,
    UniquePtrAdvancedReducerTestReplaceWithValueControlUse2Test,
    UniquePtrAdvancedReducerTestReplaceWithValueControlUse3Test,
    UniquePtrAdvancedReducerTestReplaceWithValueEffectUseTest,
    UniquePtrAdvancedReducerTestReplaceWithValueValueUseTest, UniquePtrAdvancedReducerTestRevisitTest,
    UniquePtrGraphReducerTestForwarding1Test, UniquePtrGraphReducerTestForwarding2Test,
    UniquePtrGraphReducerTestForwarding3Test, UniquePtrGraphReducerTestNodeIsDeadAfterReplaceTest,
    UniquePtrGraphReducerTestOrderTest, UniquePtrGraphReducerTestReduceAgainAfterChangedTest,
    UniquePtrGraphReducerTestReduceForward1Test, UniquePtrGraphReducerTestReduceGraphFromEnd1Test,
    UniquePtrGraphReducerTestReduceGraphFromEnd2Test, UniquePtrGraphReducerTestReduceInPlace1Test,
    UniquePtrGraphReducerTestReduceInPlace2Test, UniquePtrGraphReducerTestReduceNew1Test,
    UniquePtrGraphReducerTestReduceOnceForEveryReducerTest, UniquePtrGraphReducerTestSortForwardReduceTest,
    UniquePtrGraphReducerTestSorter1Test, UniquePtrGraphReducerTestWrapping1Test,
    UniquePtrGraphReducerTestWrapping2Test, allocator, make_unique,
};
use crate::lib::ostream::basic_ostream;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{TupleNodePtrMatcher, TupleNodePtrMatcherNode, TupleNodePtrNodeNode_4, tuple, tuple_2};
use crate::src::base::flags::Flags;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, GraphReducer, Reducer, Reduction};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::node::{Node, NodeUses};
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{Operator, OperatorProperty, PrintVerbosity};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::zone::zone::ZoneObject;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    unordered_elements_are_node, unordered_elements_are_node_node,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_le_u32_u32, cmp_helper_lt_u32_u32, cmp_helper_ne_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_advanced_reducer_test, get_type_id_graph_reducer_test,
};
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixinVtable, WithZoneMixin};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    DefaultValue, OnceAction_2, ReturnAction, return_,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAreMatcher, PredicateFormatterFromMatcher, PredicateFormatterFromMatcherNodePtrTupleElementsAreMatcher,
    UnorderedElementsAreMatcher, UnorderedElementsAreMatcherNode, elements_are_3,
    make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_nice_strict::StrictMock;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    FunctionMocker, MockSpec, MockSpec_3, Sequence, TypedExpectation_13, UntypedFunctionMockerBase,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::WithoutMatchers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_ptr_ptr,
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
pub struct MockAdvancedReducerEditor {
    pub base: AdvancedReducerEditor,
    pub gmock01_revisit_16: FunctionMocker,
    pub gmock02_replace_17: FunctionMocker,
    pub gmock03_replace_18: FunctionMocker,
    pub gmock04_replace_with_value_19: FunctionMocker,
}

impl MockAdvancedReducerEditor {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut AdvancedReducerEditor) = AdvancedReducerEditor::new();
        (*this).base.vptr = &raw const MOCK_ADVANCED_REDUCER_EDITOR_VTABLE.0.0.slots as *const rt::Table;
        FunctionMocker::construct_20(&raw mut (*this).gmock01_revisit_16);
        FunctionMocker::construct_21(&raw mut (*this).gmock02_replace_17);
        FunctionMocker::construct_22(&raw mut (*this).gmock03_replace_18);
        FunctionMocker::construct_23(&raw mut (*this).gmock04_replace_with_value_19);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MOCK_ADVANCED_REDUCER_EDITOR_VTABLE.0.0.slots as *const rt::Table;
        FunctionMocker::destroy_23(&raw mut (*this).gmock04_replace_with_value_19);
        FunctionMocker::destroy_22(&raw mut (*this).gmock03_replace_18);
        FunctionMocker::destroy_21(&raw mut (*this).gmock02_replace_17);
        FunctionMocker::destroy_20(&raw mut (*this).gmock01_revisit_16);
        AdvancedReducerEditor::destroy(this as *mut AdvancedReducerEditor);
    }

    #[inline]
    pub unsafe fn revisit(this: *mut Self, gmock_a0: *mut Node) {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock01_revisit_16.base,
            this as *const rt::c_void,
            c"Revisit".as_ptr(),
        );
        FunctionMocker::invoke::<*mut Node>(&raw mut (*this).gmock01_revisit_16, gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_revisit(ret: *mut MockSpec_3, this: *mut Self, gmock_a0: *const Matcher<*mut Node>) {
        UntypedFunctionMockerBase::register_owner(&raw mut (*this).gmock01_revisit_16.base, this as *const rt::c_void);
        FunctionMocker::with::<*mut Node>(
            ret,
            &raw mut (*this).gmock01_revisit_16,
            &mut rt::scoped(<Matcher<*mut Node>>::new_copy(gmock_a0)).0,
        );
    }

    #[inline]
    pub unsafe fn replace(this: *mut Self, gmock_a0: *mut Node, gmock_a1: *mut Node) {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock02_replace_17.base,
            this as *const rt::c_void,
            c"Replace".as_ptr(),
        );
        FunctionMocker::invoke_fn_node(&raw mut (*this).gmock02_replace_17, gmock_a0, gmock_a1);
    }

    #[inline]
    pub unsafe fn gmock_replace(
        ret: *mut MockSpec<TupleNodePtrMatcher>,
        this: *mut Self,
        gmock_a0: *const Matcher<*mut Node>,
        gmock_a1: *const Matcher<*mut Node>,
    ) {
        UntypedFunctionMockerBase::register_owner(&raw mut (*this).gmock02_replace_17.base, this as *const rt::c_void);
        FunctionMocker::with_matcher::<*mut Node, *mut Node, *mut Node>(
            ret,
            &raw mut (*this).gmock02_replace_17,
            &mut rt::scoped(<Matcher<*mut Node>>::new_copy(gmock_a0)).0,
            &mut rt::scoped(<Matcher<*mut Node>>::new_copy(gmock_a1)).0,
        );
    }

    #[inline]
    pub unsafe fn replace_with_gmock_a2(this: *mut Self, gmock_a0: *mut Node, gmock_a1: *mut Node, gmock_a2: u32) {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock03_replace_18.base,
            this as *const rt::c_void,
            c"Replace".as_ptr(),
        );
        FunctionMocker::invoke_fn_u32(&raw mut (*this).gmock03_replace_18, gmock_a0, gmock_a1, gmock_a2);
    }

    #[inline]
    pub unsafe fn replace_with_value(
        this: *mut Self,
        gmock_a0: *mut Node,
        gmock_a1: *mut Node,
        gmock_a2: *mut Node,
        gmock_a3: *mut Node,
    ) {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock04_replace_with_value_19.base,
            this as *const rt::c_void,
            c"ReplaceWithValue".as_ptr(),
        );
        FunctionMocker::invoke_fn_node_2(
            &raw mut (*this).gmock04_replace_with_value_19,
            gmock_a0,
            gmock_a1,
            gmock_a2,
            gmock_a3,
        );
    }

    #[inline]
    pub unsafe fn gmock_replace_with_value(
        ret: *mut MockSpec<TupleNodePtrMatcherNode>,
        this: *mut Self,
        gmock_a0: *const Matcher<*mut Node>,
        gmock_a1: *const Matcher<*mut Node>,
        gmock_a2: *const Matcher<*mut Node>,
        gmock_a3: *const Matcher<*mut Node>,
    ) {
        UntypedFunctionMockerBase::register_owner(
            &raw mut (*this).gmock04_replace_with_value_19.base,
            this as *const rt::c_void,
        );
        FunctionMocker::with_fn(
            ret,
            &raw mut (*this).gmock04_replace_with_value_19,
            &mut rt::scoped(<Matcher<*mut Node>>::new_copy(gmock_a0)).0,
            &mut rt::scoped(<Matcher<*mut Node>>::new_copy(gmock_a1)).0,
            &mut rt::scoped(<Matcher<*mut Node>>::new_copy(gmock_a2)).0,
            &mut rt::scoped(<Matcher<*mut Node>>::new_copy(gmock_a3)).0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockAdvancedReducerEditorVtable {
    pub destroy: unsafe fn(*mut MockAdvancedReducerEditor),
    pub delete: unsafe fn(*mut MockAdvancedReducerEditor),
    pub replace: unsafe fn(*mut MockAdvancedReducerEditor, *mut Node, *mut Node),
    pub replace_2: unsafe fn(*mut MockAdvancedReducerEditor, *mut Node, *mut Node, u32),
    pub revisit: unsafe fn(*mut MockAdvancedReducerEditor, *mut Node),
    pub replace_with_value: unsafe fn(*mut MockAdvancedReducerEditor, *mut Node, *mut Node, *mut Node, *mut Node),
}

pub static MOCK_ADVANCED_REDUCER_EDITOR_VTABLE: rt::Const<(rt::VTable<MockAdvancedReducerEditorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockAdvancedReducerEditorVtable {
            destroy: MockAdvancedReducerEditor::destroy,
            delete: |p0| unsafe {
                MockAdvancedReducerEditor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            replace: MockAdvancedReducerEditor::replace,
            replace_2: MockAdvancedReducerEditor::replace_with_gmock_a2,
            revisit: MockAdvancedReducerEditor::revisit,
            replace_with_value: MockAdvancedReducerEditor::replace_with_value,
        },
    },));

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
        op_name: *const i8,
        value_in: usize,
        value_out: usize,
    ) {
        Operator::construct(this as *mut Operator, opcode, properties, op_name, value_in, 0, 0, value_out, 0, 0);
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

pub const OPCODE_A0: u8 = 10;

pub const OPCODE_A1: u8 = 11;

pub const OPCODE_A2: u8 = 12;

pub const OPCODE_B0: u8 = 20;

pub const OPCODE_B1: u8 = 21;

pub const OPCODE_B2: u8 = 22;

pub const OPCODE_C0: u8 = 30;

pub const OPCODE_C1: u8 = 31;

pub const OPCODE_C2: u8 = 32;

pub static OP_A0: rt::Global<TestOperator> = rt::Global::zeroed();

pub unsafe fn start_op_a0() {
    TestOperator::construct(
        OP_A0.p(),
        OPCODE_A0 as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
        c"opa1".as_ptr(),
        0,
        1,
    );
}

pub static OP_A1: rt::Global<TestOperator> = rt::Global::zeroed();

pub unsafe fn start_op_a1() {
    TestOperator::construct(
        OP_A1.p(),
        OPCODE_A1 as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"opa2".as_ptr(),
        1,
        1,
    );
}

pub static OP_A2: rt::Global<TestOperator> = rt::Global::zeroed();

pub unsafe fn start_op_a2() {
    TestOperator::construct(
        OP_A2.p(),
        OPCODE_A2 as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"opa3".as_ptr(),
        2,
        1,
    );
}

pub static OP_B0: rt::Global<TestOperator> = rt::Global::zeroed();

pub unsafe fn start_op_b0() {
    TestOperator::construct(
        OP_B0.p(),
        OPCODE_B0 as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
        c"opb0".as_ptr(),
        0,
        1,
    );
}

pub static OP_B1: rt::Global<TestOperator> = rt::Global::zeroed();

pub unsafe fn start_op_b1() {
    TestOperator::construct(
        OP_B1.p(),
        OPCODE_B1 as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
        c"opb1".as_ptr(),
        1,
        1,
    );
}

pub static OP_B2: rt::Global<TestOperator> = rt::Global::zeroed();

pub unsafe fn start_op_b2() {
    TestOperator::construct(
        OP_B2.p(),
        OPCODE_B2 as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
        c"opb2".as_ptr(),
        2,
        1,
    );
}

pub static OP_C0: rt::Global<TestOperator> = rt::Global::zeroed();

pub unsafe fn start_op_c0() {
    TestOperator::construct(
        OP_C0.p(),
        OPCODE_C0 as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
        c"opc0".as_ptr(),
        0,
        1,
    );
}

pub static OP_C1: rt::Global<TestOperator> = rt::Global::zeroed();

pub unsafe fn start_op_c1() {
    TestOperator::construct(
        OP_C1.p(),
        OPCODE_C1 as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
        c"opc1".as_ptr(),
        1,
        1,
    );
}

pub static OP_C2: rt::Global<TestOperator> = rt::Global::zeroed();

pub unsafe fn start_op_c2() {
    TestOperator::construct(
        OP_C2.p(),
        OPCODE_C2 as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
        c"opc2".as_ptr(),
        2,
        1,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockReducer {
    pub base: Reducer,
    pub gmock10_reducer_name_59: FunctionMocker,
    pub gmock01_reduce_60: FunctionMocker,
}

impl MockReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut Reducer) = Reducer::new();
        (*this).base.vptr = &raw const MOCK_REDUCER_VTABLE.0.0.slots as *const rt::Table;
        FunctionMocker::construct_3(&raw mut (*this).gmock10_reducer_name_59);
        FunctionMocker::construct_11(&raw mut (*this).gmock01_reduce_60);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MOCK_REDUCER_VTABLE.0.0.slots as *const rt::Table;
        FunctionMocker::destroy_11(&raw mut (*this).gmock01_reduce_60);
        FunctionMocker::destroy_3(&raw mut (*this).gmock10_reducer_name_59);
        Reducer::destroy(this as *mut Reducer);
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*(this as *mut Self)).gmock10_reducer_name_59.base,
            this as *const rt::c_void,
            c"reducer_name".as_ptr(),
        );
        FunctionMocker::invoke_2::<*const i8>(&raw mut (*(this as *mut Self)).gmock10_reducer_name_59)
    }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, gmock_a0: *mut Node) -> Reduction {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock01_reduce_60.base,
            this as *const rt::c_void,
            c"Reduce".as_ptr(),
        );
        FunctionMocker::invoke_3::<*mut Node, Reduction>(&raw mut (*this).gmock01_reduce_60, gmock_a0)
    }

    #[inline]
    pub unsafe fn gmock_reduce(ret: *mut MockSpec_3, this: *mut Self, gmock_a0: *const Matcher<*mut Node>) {
        UntypedFunctionMockerBase::register_owner(&raw mut (*this).gmock01_reduce_60.base, this as *const rt::c_void);
        FunctionMocker::with::<*mut Node>(
            ret,
            &raw mut (*this).gmock01_reduce_60,
            &mut rt::scoped(<Matcher<*mut Node>>::new_copy(gmock_a0)).0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockReducerVtable {
    pub destroy: unsafe fn(*mut MockReducer),
    pub delete: unsafe fn(*mut MockReducer),
    pub reducer_name: unsafe fn(*const MockReducer) -> *const i8,
    pub finalize: unsafe fn(*mut MockReducer),
    pub reduce: unsafe fn(*mut MockReducer, *mut Node) -> Reduction,
}

pub static MOCK_REDUCER_VTABLE: rt::Const<(rt::VTable<MockReducerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MockReducerVtable {
        destroy: MockReducer::destroy,
        delete: |p0| unsafe {
            MockReducer::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: MockReducer::reducer_name,
        finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
        reduce: MockReducer::reduce,
    },
},));

/// Replaces all "A" operators with "B" operators without creating new nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InPlaceABReducer {
    pub base: Reducer,
}

impl InPlaceABReducer {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Reducer::new() };
        this.base.vptr = &raw const IN_PLACE_AB_REDUCER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Reducer::destroy(this as *mut Reducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"InPlaceABReducer".as_ptr() }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Operator::opcode(Node::op(node)) {
            10 /* kOpcodeA0 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"0".as_ptr(), c"node->InputCount()".as_ptr(), &0, &Node::input_count(node));
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 71, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                NodeProperties::change_op(node, OP_B0.p() as *const Operator);
                return Reducer::replace(node);
            }
            11 /* kOpcodeA1 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"1".as_ptr(), c"node->InputCount()".as_ptr(), &1, &Node::input_count(node));
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 75, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                NodeProperties::change_op(node, OP_B1.p() as *const Operator);
                return Reducer::replace(node);
            }
            12 /* kOpcodeA2 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"2".as_ptr(), c"node->InputCount()".as_ptr(), &2, &Node::input_count(node));
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 79, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                NodeProperties::change_op(node, OP_B2.p() as *const Operator);
                return Reducer::replace(node);
            }
            _ => {}
        }
        Reducer::no_change()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InPlaceABReducerVtable {
    pub destroy: unsafe fn(*mut InPlaceABReducer),
    pub delete: unsafe fn(*mut InPlaceABReducer),
    pub reducer_name: unsafe fn(*const InPlaceABReducer) -> *const i8,
    pub finalize: unsafe fn(*mut InPlaceABReducer),
    pub reduce: unsafe fn(*mut InPlaceABReducer, *mut Node) -> Reduction,
}

pub static IN_PLACE_AB_REDUCER_VTABLE: rt::Const<(rt::VTable<InPlaceABReducerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InPlaceABReducerVtable {
            destroy: InPlaceABReducer::destroy,
            delete: |p0| unsafe {
                InPlaceABReducer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: InPlaceABReducer::reducer_name,
            finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
            reduce: InPlaceABReducer::reduce,
        },
    },));

/// Replaces all "A" operators with "B" operators by allocating new nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewABReducer {
    pub base: Reducer,
    pub graph: *mut TFGraph,
}

impl NewABReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Reducer::destroy(this as *mut Reducer); }

    #[inline]
    pub unsafe fn new(graph: *mut TFGraph) -> Self {
        let mut this = Self { base: Reducer::new(), graph };
        this.base.vptr = &raw const NEW_AB_REDUCER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"NewABReducer".as_ptr() }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Operator::opcode(Node::op(node)) {
            10 /* kOpcodeA0 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"0".as_ptr(), c"node->InputCount()".as_ptr(), &0, &Node::input_count(node));
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 98, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                return Reducer::replace(TFGraph::new_node_2((*this).graph, OP_B0.p() as *const Operator));
            }
            11 /* kOpcodeA1 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"1".as_ptr(), c"node->InputCount()".as_ptr(), &1, &Node::input_count(node));
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 101, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                return Reducer::replace(TFGraph::new_node_operator_node((*this).graph, OP_B1.p() as *const Operator, Node::input_at(node, 0)));
            }
            12 /* kOpcodeA2 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"2".as_ptr(), c"node->InputCount()".as_ptr(), &2, &Node::input_count(node));
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 104, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                return Reducer::replace(TFGraph::new_node_node_operator_node((*this).graph, OP_B2.p() as *const Operator, Node::input_at(node, 0), Node::input_at(node, 1)));
            }
            _ => {}
        }
        Reducer::no_change()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewABReducerVtable {
    pub destroy: unsafe fn(*mut NewABReducer),
    pub delete: unsafe fn(*mut NewABReducer),
    pub reducer_name: unsafe fn(*const NewABReducer) -> *const i8,
    pub finalize: unsafe fn(*mut NewABReducer),
    pub reduce: unsafe fn(*mut NewABReducer, *mut Node) -> Reduction,
}

pub static NEW_AB_REDUCER_VTABLE: rt::Const<(rt::VTable<NewABReducerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NewABReducerVtable {
        destroy: NewABReducer::destroy,
        delete: |p0| unsafe {
            NewABReducer::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: NewABReducer::reducer_name,
        finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
        reduce: NewABReducer::reduce,
    },
},));

/// Wraps all "kOpA0" nodes in "kOpB1" operators by allocating new nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct A0Wrapper {
    pub base: Reducer,
    pub graph: *mut TFGraph,
}

impl A0Wrapper {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Reducer::destroy(this as *mut Reducer); }

    #[inline]
    pub unsafe fn new(graph: *mut TFGraph) -> Self {
        let mut this = Self { base: Reducer::new(), graph };
        this.base.vptr = &raw const A0_WRAPPER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"A0Wrapper".as_ptr() }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Operator::opcode(Node::op(node)) {
            10 /* kOpcodeA0 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"0".as_ptr(), c"node->InputCount()".as_ptr(), &0, &Node::input_count(node));
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 126, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                return Reducer::replace(TFGraph::new_node_operator_node((*this).graph, OP_B1.p() as *const Operator, node));
            }
            _ => {}
        }
        Reducer::no_change()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct A0WrapperVtable {
    pub destroy: unsafe fn(*mut A0Wrapper),
    pub delete: unsafe fn(*mut A0Wrapper),
    pub reducer_name: unsafe fn(*const A0Wrapper) -> *const i8,
    pub finalize: unsafe fn(*mut A0Wrapper),
    pub reduce: unsafe fn(*mut A0Wrapper, *mut Node) -> Reduction,
}

pub static A0_WRAPPER_VTABLE: rt::Const<(rt::VTable<A0WrapperVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: A0WrapperVtable {
        destroy: A0Wrapper::destroy,
        delete: |p0| unsafe {
            A0Wrapper::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: A0Wrapper::reducer_name,
        finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
        reduce: A0Wrapper::reduce,
    },
},));

/// Wraps all "kOpB0" nodes in two "kOpC1" operators by allocating new nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct B0Wrapper {
    pub base: Reducer,
    pub graph: *mut TFGraph,
}

impl B0Wrapper {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Reducer::destroy(this as *mut Reducer); }

    #[inline]
    pub unsafe fn new(graph: *mut TFGraph) -> Self {
        let mut this = Self { base: Reducer::new(), graph };
        this.base.vptr = &raw const B0_WRAPPER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"B0Wrapper".as_ptr() }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Operator::opcode(Node::op(node)) {
            20 /* kOpcodeB0 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"0".as_ptr(), c"node->InputCount()".as_ptr(), &0, &Node::input_count(node));
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 147, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                return Reducer::replace(TFGraph::new_node_operator_node((*this).graph, OP_C1.p() as *const Operator, TFGraph::new_node_operator_node((*this).graph, OP_C1.p() as *const Operator, node)));
            }
            _ => {}
        }
        Reducer::no_change()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct B0WrapperVtable {
    pub destroy: unsafe fn(*mut B0Wrapper),
    pub delete: unsafe fn(*mut B0Wrapper),
    pub reducer_name: unsafe fn(*const B0Wrapper) -> *const i8,
    pub finalize: unsafe fn(*mut B0Wrapper),
    pub reduce: unsafe fn(*mut B0Wrapper, *mut Node) -> Reduction,
}

pub static B0_WRAPPER_VTABLE: rt::Const<(rt::VTable<B0WrapperVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: B0WrapperVtable {
        destroy: B0Wrapper::destroy,
        delete: |p0| unsafe {
            B0Wrapper::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: B0Wrapper::reducer_name,
        finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
        reduce: B0Wrapper::reduce,
    },
},));

/// Replaces all "kOpA1" nodes with the first input.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct A1Forwarder {
    pub base: Reducer,
}

impl A1Forwarder {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Reducer::new() };
        this.base.vptr = &raw const A1_FORWARDER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Reducer::destroy(this as *mut Reducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"A1Forwarder".as_ptr() }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Operator::opcode(Node::op(node)) {
            11 /* kOpcodeA1 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"1".as_ptr(), c"node->InputCount()".as_ptr(), &1, &Node::input_count(node));
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 165, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                return Reducer::replace(Node::input_at(node, 0));
            }
            _ => {}
        }
        Reducer::no_change()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct A1ForwarderVtable {
    pub destroy: unsafe fn(*mut A1Forwarder),
    pub delete: unsafe fn(*mut A1Forwarder),
    pub reducer_name: unsafe fn(*const A1Forwarder) -> *const i8,
    pub finalize: unsafe fn(*mut A1Forwarder),
    pub reduce: unsafe fn(*mut A1Forwarder, *mut Node) -> Reduction,
}

pub static A1_FORWARDER_VTABLE: rt::Const<(rt::VTable<A1ForwarderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: A1ForwarderVtable {
        destroy: A1Forwarder::destroy,
        delete: |p0| unsafe {
            A1Forwarder::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: A1Forwarder::reducer_name,
        finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
        reduce: A1Forwarder::reduce,
    },
},));

/// Replaces all "kOpB1" nodes with the first input.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct B1Forwarder {
    pub base: Reducer,
}

impl B1Forwarder {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Reducer::new() };
        this.base.vptr = &raw const B1_FORWARDER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Reducer::destroy(this as *mut Reducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"B1Forwarder".as_ptr() }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Operator::opcode(Node::op(node)) {
            21 /* kOpcodeB1 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"1".as_ptr(), c"node->InputCount()".as_ptr(), &1, &Node::input_count(node));
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 180, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                return Reducer::replace(Node::input_at(node, 0));
            }
            _ => {}
        }
        Reducer::no_change()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct B1ForwarderVtable {
    pub destroy: unsafe fn(*mut B1Forwarder),
    pub delete: unsafe fn(*mut B1Forwarder),
    pub reducer_name: unsafe fn(*const B1Forwarder) -> *const i8,
    pub finalize: unsafe fn(*mut B1Forwarder),
    pub reduce: unsafe fn(*mut B1Forwarder, *mut Node) -> Reduction,
}

pub static B1_FORWARDER_VTABLE: rt::Const<(rt::VTable<B1ForwarderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: B1ForwarderVtable {
        destroy: B1Forwarder::destroy,
        delete: |p0| unsafe {
            B1Forwarder::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: B1Forwarder::reducer_name,
        finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
        reduce: B1Forwarder::reduce,
    },
},));

/// Replaces all "B" operators with "C" operators without creating new nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InPlaceBCReducer {
    pub base: Reducer,
}

impl InPlaceBCReducer {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Reducer::new() };
        this.base.vptr = &raw const IN_PLACE_BC_REDUCER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Reducer::destroy(this as *mut Reducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"InPlaceBCReducer".as_ptr() }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Operator::opcode(Node::op(node)) {
            20 /* kOpcodeB0 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"0".as_ptr(), c"node->InputCount()".as_ptr(), &0, &Node::input_count(node));
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 195, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                NodeProperties::change_op(node, OP_C0.p() as *const Operator);
                return Reducer::replace(node);
            }
            21 /* kOpcodeB1 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"1".as_ptr(), c"node->InputCount()".as_ptr(), &1, &Node::input_count(node));
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 199, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                NodeProperties::change_op(node, OP_C1.p() as *const Operator);
                return Reducer::replace(node);
            }
            22 /* kOpcodeB2 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"2".as_ptr(), c"node->InputCount()".as_ptr(), &2, &Node::input_count(node));
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 203, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                NodeProperties::change_op(node, OP_C2.p() as *const Operator);
                return Reducer::replace(node);
            }
            _ => {}
        }
        Reducer::no_change()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InPlaceBCReducerVtable {
    pub destroy: unsafe fn(*mut InPlaceBCReducer),
    pub delete: unsafe fn(*mut InPlaceBCReducer),
    pub reducer_name: unsafe fn(*const InPlaceBCReducer) -> *const i8,
    pub finalize: unsafe fn(*mut InPlaceBCReducer),
    pub reduce: unsafe fn(*mut InPlaceBCReducer, *mut Node) -> Reduction,
}

pub static IN_PLACE_BC_REDUCER_VTABLE: rt::Const<(rt::VTable<InPlaceBCReducerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InPlaceBCReducerVtable {
            destroy: InPlaceBCReducer::destroy,
            delete: |p0| unsafe {
                InPlaceBCReducer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: InPlaceBCReducer::reducer_name,
            finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
            reduce: InPlaceBCReducer::reduce,
        },
    },));

/// Swaps the inputs to "kOp2A" and "kOp2B" nodes based on ids.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AB2Sorter {
    pub base: Reducer,
}

impl AB2Sorter {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Reducer::new() };
        this.base.vptr = &raw const AB2_SORTER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Reducer::destroy(this as *mut Reducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"AB2Sorter".as_ptr() }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Operator::opcode(Node::op(node)) {
            12 /* kOpcodeA2 */ | 22 /* kOpcodeB2 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"2".as_ptr(), c"node->InputCount()".as_ptr(), &2, &Node::input_count(node));
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 220, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                let x = Node::input_at(node, 0);
                let y = Node::input_at(node, 1);
                if Node::id(x) > Node::id(y) {
                    Node::replace_input(node, 0, y);
                    Node::replace_input(node, 1, x);
                    return Reducer::replace(node);
                }
            }
            _ => {}
        }
        Reducer::no_change()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AB2SorterVtable {
    pub destroy: unsafe fn(*mut AB2Sorter),
    pub delete: unsafe fn(*mut AB2Sorter),
    pub reducer_name: unsafe fn(*const AB2Sorter) -> *const i8,
    pub finalize: unsafe fn(*mut AB2Sorter),
    pub reduce: unsafe fn(*mut AB2Sorter, *mut Node) -> Reduction,
}

pub static AB2_SORTER_VTABLE: rt::Const<(rt::VTable<AB2SorterVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AB2SorterVtable {
        destroy: AB2Sorter::destroy,
        delete: |p0| unsafe {
            AB2Sorter::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: AB2Sorter::reducer_name,
        finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
        reduce: AB2Sorter::reduce,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
    pub graph: TFGraph,
    pub tick_counter: TickCounter,
}

impl AdvancedReducerTest {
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
        *(this as *mut *const rt::Table) = &raw const ADVANCED_REDUCER_TEST_VTABLE.0.0.slots as *const rt::Table;
        TFGraph::construct(
            &raw mut (*this).graph,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        (*this).tick_counter = TickCounter::new();
    }

    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut TFGraph { &raw mut (*this).graph }

    #[inline]
    pub unsafe fn tick_counter(this: *mut Self) -> *mut TickCounter { &raw mut (*this).tick_counter }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTestVtable {
    pub destroy: unsafe fn(*mut AdvancedReducerTest),
    pub delete: unsafe fn(*mut AdvancedReducerTest),
    pub set_up: unsafe fn(*mut AdvancedReducerTest),
    pub tear_down: unsafe fn(*mut AdvancedReducerTest),
    pub test_body: unsafe fn(*mut AdvancedReducerTest),
    pub setup: unsafe fn(*mut AdvancedReducerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ADVANCED_REDUCER_TEST_VTABLE: rt::Const<(rt::VTable<AdvancedReducerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AdvancedReducerTestVtable {
            destroy: AdvancedReducerTest::destroy,
            delete: |p0| unsafe {
                AdvancedReducerTest::destroy(p0);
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
pub struct AdvancedReducerTestReplaceTest {
    pub base: AdvancedReducerTest,
}

impl AdvancedReducerTestReplaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(e = StrictMock::<MockAdvancedReducerEditor>::construct());
        let mut r = AdvancedReducerTestReplaceTestTestBodyDummyReducer::new(e as *mut AdvancedReducerEditor);
        let node0 = TFGraph::new_node_2(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            OP_A0.p() as *const Operator,
        );
        let node1 = TFGraph::new_node_operator_node(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            OP_A1.p() as *const Operator,
            node0,
        );
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_3, MockSpec<TupleNodePtrMatcher>);
            MockAdvancedReducerEditor::gmock_replace(
                t_3.p(),
                e as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::construct_from_value(t.p(), node0);
                    t.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_value(t_2.p(), node0);
                    t_2.live()
                },
            );
            MockSpec::<TupleNodePtrMatcher>::internal_expected_at::<tuple_2<*mut Node, *mut Node>, function_111>(
                MockSpec::<TupleNodePtrMatcher>::call(
                    t_3.live(),
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                263,
                c"e".as_ptr(),
                c"Replace(node0, node0)".as_ptr(),
            );
        }
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_3, MockSpec<TupleNodePtrMatcher>);
            MockAdvancedReducerEditor::gmock_replace(
                t_3.p(),
                e as *mut MockAdvancedReducerEditor,
                {
                    <Matcher<*mut Node>>::construct_from_value(t.p(), node1);
                    t.live()
                },
                {
                    <Matcher<*mut Node>>::construct_from_value(t_2.p(), node1);
                    t_2.live()
                },
            );
            MockSpec::<TupleNodePtrMatcher>::internal_expected_at::<tuple_2<*mut Node, *mut Node>, function_111>(
                MockSpec::<TupleNodePtrMatcher>::call(
                    t_3.live(),
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                264,
                c"e".as_ptr(),
                c"Replace(node1, node1)".as_ptr(),
            );
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        AdvancedReducerTestReplaceTestTestBodyDummyReducer::reduce(&raw mut r, node0).changed()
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
                            __data: c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        265,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Reduce(node0).Changed()".as_ptr(),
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
                        AdvancedReducerTestReplaceTestTestBodyDummyReducer::reduce(&raw mut r, node1).changed()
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
                            __data: c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        266,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Reduce(node1).Changed()".as_ptr(),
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
        rt::temp!(t_4, UniquePtrAdvancedReducerTestReplaceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AdvancedReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Replace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    250,
                );
                t_2.live()
            },
            get_type_id_advanced_reducer_test(),
            SuiteApiResolver::<AdvancedReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                250,
            ),
            SuiteApiResolver::<AdvancedReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                250,
            ),
            UniquePtrAdvancedReducerTestReplaceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AdvancedReducerTestReplaceTest>>(
                    TestFactoryImplVtable::<AdvancedReducerTestReplaceTest>::new_advanced_reducer_test_replace_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTestReplaceTestTestBodyDummyReducer {
    pub base: AdvancedReducer,
}

impl AdvancedReducerTestReplaceTestTestBodyDummyReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AdvancedReducer::destroy(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn new(editor: *mut AdvancedReducerEditor) -> Self {
        let mut this = Self { base: AdvancedReducer::new(editor) };
        this.base.base.vptr =
            &raw const ADVANCED_REDUCER_TEST_REPLACE_TEST_TEST_BODY_DUMMY_REDUCER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"DummyReducer".as_ptr() }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        AdvancedReducer::replace_with_replacement(this as *mut AdvancedReducer, node, node);
        Reducer::no_change()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTestReplaceTestTestBodyDummyReducerVtable {
    pub destroy: unsafe fn(*mut AdvancedReducerTestReplaceTestTestBodyDummyReducer),
    pub delete: unsafe fn(*mut AdvancedReducerTestReplaceTestTestBodyDummyReducer),
    pub reducer_name: unsafe fn(*const AdvancedReducerTestReplaceTestTestBodyDummyReducer) -> *const i8,
    pub finalize: unsafe fn(*mut AdvancedReducerTestReplaceTestTestBodyDummyReducer),
    pub reduce: unsafe fn(*mut AdvancedReducerTestReplaceTestTestBodyDummyReducer, *mut Node) -> Reduction,
}

pub static ADVANCED_REDUCER_TEST_REPLACE_TEST_TEST_BODY_DUMMY_REDUCER_VTABLE: rt::Const<(
    rt::VTable<AdvancedReducerTestReplaceTestTestBodyDummyReducerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AdvancedReducerTestReplaceTestTestBodyDummyReducerVtable {
        destroy: AdvancedReducerTestReplaceTestTestBodyDummyReducer::destroy,
        delete: |p0| unsafe {
            AdvancedReducerTestReplaceTestTestBodyDummyReducer::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: AdvancedReducerTestReplaceTestTestBodyDummyReducer::reducer_name,
        finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
        reduce: AdvancedReducerTestReplaceTestTestBodyDummyReducer::reduce,
    },
},));

impl AdvancedReducerTestReplaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AdvancedReducerTest::construct(this as *mut AdvancedReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const ADVANCED_REDUCER_TEST_REPLACE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AdvancedReducerTest::destroy(this as *mut AdvancedReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTestReplaceTestVtable {
    pub destroy: unsafe fn(*mut AdvancedReducerTestReplaceTest),
    pub delete: unsafe fn(*mut AdvancedReducerTestReplaceTest),
    pub set_up: unsafe fn(*mut AdvancedReducerTestReplaceTest),
    pub tear_down: unsafe fn(*mut AdvancedReducerTestReplaceTest),
    pub test_body: unsafe fn(*mut AdvancedReducerTestReplaceTest),
    pub setup: unsafe fn(*mut AdvancedReducerTestReplaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ADVANCED_REDUCER_TEST_REPLACE_TEST_VTABLE: rt::Const<(rt::VTable<AdvancedReducerTestReplaceTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AdvancedReducerTestReplaceTestVtable {
            destroy: AdvancedReducerTestReplaceTest::destroy,
            delete: |p0| unsafe {
                AdvancedReducerTestReplaceTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: AdvancedReducerTestReplaceTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTestRevisitTest {
    pub base: AdvancedReducerTest,
}

impl AdvancedReducerTestRevisitTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(e = StrictMock::<MockAdvancedReducerEditor>::construct());
        let mut r = AdvancedReducerTestRevisitTestTestBodyDummyReducer::new(e as *mut AdvancedReducerEditor);
        let node0 = TFGraph::new_node_2(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            OP_A0.p() as *const Operator,
        );
        let node1 = TFGraph::new_node_operator_node(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            OP_A1.p() as *const Operator,
            node0,
        );
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, MockSpec_3);
            MockAdvancedReducerEditor::gmock_revisit(t_2.p(), e as *mut MockAdvancedReducerEditor, {
                <Matcher<*mut Node>>::construct_from_value(t.p(), node0);
                t.live()
            });
            MockSpec_3::internal_expected_at::<tuple<*mut Node>, function<*const __policy_storage, *mut Node>>(
                MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                283,
                c"e".as_ptr(),
                c"Revisit(node0)".as_ptr(),
            );
        }
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, MockSpec_3);
            MockAdvancedReducerEditor::gmock_revisit(t_2.p(), e as *mut MockAdvancedReducerEditor, {
                <Matcher<*mut Node>>::construct_from_value(t.p(), node1);
                t.live()
            });
            MockSpec_3::internal_expected_at::<tuple<*mut Node>, function<*const __policy_storage, *mut Node>>(
                MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                284,
                c"e".as_ptr(),
                c"Revisit(node1)".as_ptr(),
            );
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        AdvancedReducerTestRevisitTestTestBodyDummyReducer::reduce(&raw mut r, node0).changed()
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
                            __data: c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        285,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Reduce(node0).Changed()".as_ptr(),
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
                        AdvancedReducerTestRevisitTestTestBodyDummyReducer::reduce(&raw mut r, node1).changed()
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
                            __data: c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        286,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Reduce(node1).Changed()".as_ptr(),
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

pub static ADVANCED_REDUCER_TEST_REVISIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_advanced_reducer_test_revisit_test_test_info() {
    *ADVANCED_REDUCER_TEST_REVISIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAdvancedReducerTestRevisitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AdvancedReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Revisit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    270,
                );
                t_2.live()
            },
            get_type_id_advanced_reducer_test(),
            SuiteApiResolver::<AdvancedReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                270,
            ),
            SuiteApiResolver::<AdvancedReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                270,
            ),
            UniquePtrAdvancedReducerTestRevisitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AdvancedReducerTestRevisitTest>>(
                    TestFactoryImplVtable::<AdvancedReducerTestRevisitTest>::new_advanced_reducer_test_revisit_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTestRevisitTestTestBodyDummyReducer {
    pub base: AdvancedReducer,
}

impl AdvancedReducerTestRevisitTestTestBodyDummyReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AdvancedReducer::destroy(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn new(editor: *mut AdvancedReducerEditor) -> Self {
        let mut this = Self { base: AdvancedReducer::new(editor) };
        this.base.base.vptr =
            &raw const ADVANCED_REDUCER_TEST_REVISIT_TEST_TEST_BODY_DUMMY_REDUCER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"DummyReducer".as_ptr() }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        AdvancedReducer::revisit(this as *mut AdvancedReducer, node);
        Reducer::no_change()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTestRevisitTestTestBodyDummyReducerVtable {
    pub destroy: unsafe fn(*mut AdvancedReducerTestRevisitTestTestBodyDummyReducer),
    pub delete: unsafe fn(*mut AdvancedReducerTestRevisitTestTestBodyDummyReducer),
    pub reducer_name: unsafe fn(*const AdvancedReducerTestRevisitTestTestBodyDummyReducer) -> *const i8,
    pub finalize: unsafe fn(*mut AdvancedReducerTestRevisitTestTestBodyDummyReducer),
    pub reduce: unsafe fn(*mut AdvancedReducerTestRevisitTestTestBodyDummyReducer, *mut Node) -> Reduction,
}

pub static ADVANCED_REDUCER_TEST_REVISIT_TEST_TEST_BODY_DUMMY_REDUCER_VTABLE: rt::Const<(
    rt::VTable<AdvancedReducerTestRevisitTestTestBodyDummyReducerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AdvancedReducerTestRevisitTestTestBodyDummyReducerVtable {
        destroy: AdvancedReducerTestRevisitTestTestBodyDummyReducer::destroy,
        delete: |p0| unsafe {
            AdvancedReducerTestRevisitTestTestBodyDummyReducer::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: AdvancedReducerTestRevisitTestTestBodyDummyReducer::reducer_name,
        finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
        reduce: AdvancedReducerTestRevisitTestTestBodyDummyReducer::reduce,
    },
},));

impl AdvancedReducerTestRevisitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AdvancedReducerTest::construct(this as *mut AdvancedReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const ADVANCED_REDUCER_TEST_REVISIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AdvancedReducerTest::destroy(this as *mut AdvancedReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTestRevisitTestVtable {
    pub destroy: unsafe fn(*mut AdvancedReducerTestRevisitTest),
    pub delete: unsafe fn(*mut AdvancedReducerTestRevisitTest),
    pub set_up: unsafe fn(*mut AdvancedReducerTestRevisitTest),
    pub tear_down: unsafe fn(*mut AdvancedReducerTestRevisitTest),
    pub test_body: unsafe fn(*mut AdvancedReducerTestRevisitTest),
    pub setup: unsafe fn(*mut AdvancedReducerTestRevisitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ADVANCED_REDUCER_TEST_REVISIT_TEST_VTABLE: rt::Const<(rt::VTable<AdvancedReducerTestRevisitTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AdvancedReducerTestRevisitTestVtable {
            destroy: AdvancedReducerTestRevisitTest::destroy,
            delete: |p0| unsafe {
                AdvancedReducerTestRevisitTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: AdvancedReducerTestRevisitTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReplaceWithValueReducer {
    pub base: AdvancedReducer,
}

impl ReplaceWithValueReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AdvancedReducer::destroy(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn new(editor: *mut AdvancedReducerEditor) -> Self {
        let mut this = Self { base: AdvancedReducer::new(editor) };
        this.base.base.vptr = &raw const REPLACE_WITH_VALUE_REDUCER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"ReplaceWithValueReducer".as_ptr() }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction { Reducer::no_change() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReplaceWithValueReducerVtable {
    pub destroy: unsafe fn(*mut ReplaceWithValueReducer),
    pub delete: unsafe fn(*mut ReplaceWithValueReducer),
    pub reducer_name: unsafe fn(*const ReplaceWithValueReducer) -> *const i8,
    pub finalize: unsafe fn(*mut ReplaceWithValueReducer),
    pub reduce: unsafe fn(*mut ReplaceWithValueReducer, *mut Node) -> Reduction,
}

pub static REPLACE_WITH_VALUE_REDUCER_VTABLE: rt::Const<(rt::VTable<ReplaceWithValueReducerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ReplaceWithValueReducerVtable {
            destroy: ReplaceWithValueReducer::destroy,
            delete: |p0| unsafe {
                ReplaceWithValueReducer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: ReplaceWithValueReducer::reducer_name,
            finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
            reduce: ReplaceWithValueReducer::reduce,
        },
    },));

pub static MOCK_OPERATOR: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_mock_operator() {
    Operator::construct(
        MOCK_OPERATOR.start(),
        IrOpcodeValue::Dead as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"MockOperator".as_ptr(),
        0,
        0,
        0,
        1,
        0,
        0,
    );
}

pub static MOCK_OP_EFFECT: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_mock_op_effect() {
    Operator::construct(
        MOCK_OP_EFFECT.start(),
        IrOpcodeValue::Dead as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"MockOpEffect".as_ptr(),
        0,
        1,
        0,
        1,
        1,
        0,
    );
}

pub static MOCK_OP_CONTROL: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_mock_op_control() {
    Operator::construct(
        MOCK_OP_CONTROL.start(),
        IrOpcodeValue::Dead as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"MockOpControl".as_ptr(),
        0,
        0,
        1,
        1,
        0,
        1,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTestReplaceWithValueValueUseTest {
    pub base: AdvancedReducerTest,
}

impl AdvancedReducerTestReplaceWithValueValueUseTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            common = CommonOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let node = TFGraph::new_node_2(AdvancedReducerTest::graph(this as *mut AdvancedReducerTest), MOCK_OPERATOR.p());
        let start = TFGraph::new_node_2(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::start(common, 1),
        );
        let zero = TFGraph::new_node_2(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::int32_constant(common, 0),
        );
        let use_value = TFGraph::new_node_node_node_node_16(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::return_(common, 1),
            zero,
            node,
            start,
            start,
        );
        let replacement =
            TFGraph::new_node_2(AdvancedReducerTest::graph(this as *mut AdvancedReducerTest), MOCK_OPERATOR.p());
        rt::object!(
            graph_reducer = GraphReducer::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
                std::ptr::null_mut::<TickCounter>(),
                std::ptr::null_mut::<JSHeapBroker>(),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<ObserveNodeManager>()
            )
        );
        let mut r = ReplaceWithValueReducer::new(graph_reducer as *mut AdvancedReducerEditor);
        AdvancedReducer::replace_with_value(
            &raw mut r.base,
            node,
            replacement,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"replacement".as_ptr(),
                c"use_value->InputAt(1)".as_ptr(),
                &raw const replacement,
                &Node::input_at(use_value, 1),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        321,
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        322,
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
                c"replacement->UseCount()".as_ptr(),
                &1,
                &Node::use_count(replacement),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        323,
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
                    use_value
                )),
                c"replacement->uses()".as_ptr(),
                &Node::uses(replacement),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        324,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_VALUE_USE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_advanced_reducer_test_replace_with_value_value_use_test_test_info() {
    *ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_VALUE_USE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAdvancedReducerTestReplaceWithValueValueUseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AdvancedReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReplaceWithValue_ValueUse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    311,
                );
                t_2.live()
            },
            get_type_id_advanced_reducer_test(),
            SuiteApiResolver::<AdvancedReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                311,
            ),
            SuiteApiResolver::<AdvancedReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                311,
            ),
            UniquePtrAdvancedReducerTestReplaceWithValueValueUseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AdvancedReducerTestReplaceWithValueValueUseTest>>(TestFactoryImplVtable::<AdvancedReducerTestReplaceWithValueValueUseTest>::new_advanced_reducer_test_replace_with_value_value_use_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AdvancedReducerTestReplaceWithValueValueUseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AdvancedReducerTest::construct(this as *mut AdvancedReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_VALUE_USE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AdvancedReducerTest::destroy(this as *mut AdvancedReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTestReplaceWithValueValueUseTestVtable {
    pub destroy: unsafe fn(*mut AdvancedReducerTestReplaceWithValueValueUseTest),
    pub delete: unsafe fn(*mut AdvancedReducerTestReplaceWithValueValueUseTest),
    pub set_up: unsafe fn(*mut AdvancedReducerTestReplaceWithValueValueUseTest),
    pub tear_down: unsafe fn(*mut AdvancedReducerTestReplaceWithValueValueUseTest),
    pub test_body: unsafe fn(*mut AdvancedReducerTestReplaceWithValueValueUseTest),
    pub setup: unsafe fn(*mut AdvancedReducerTestReplaceWithValueValueUseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_VALUE_USE_TEST_VTABLE: rt::Const<(
    rt::VTable<AdvancedReducerTestReplaceWithValueValueUseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AdvancedReducerTestReplaceWithValueValueUseTestVtable {
        destroy: AdvancedReducerTestReplaceWithValueValueUseTest::destroy,
        delete: |p0| unsafe {
            AdvancedReducerTestReplaceWithValueValueUseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AdvancedReducerTestReplaceWithValueValueUseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTestReplaceWithValueEffectUseTest {
    pub base: AdvancedReducerTest,
}

impl AdvancedReducerTestReplaceWithValueEffectUseTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            common = CommonOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let start = TFGraph::new_node_2(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::start(common, 1),
        );
        let node = TFGraph::new_node_operator_node(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            MOCK_OP_EFFECT.p(),
            start,
        );
        let use_control = TFGraph::new_node_operator_node(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::merge(common, 1),
            start,
        );
        let use_effect = TFGraph::new_node_node_operator_node(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::effect_phi(common, 1),
            node,
            use_control,
        );
        let replacement =
            TFGraph::new_node_2(AdvancedReducerTest::graph(this as *mut AdvancedReducerTest), MOCK_OPERATOR.p());
        rt::object!(
            graph_reducer = GraphReducer::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
                std::ptr::null_mut::<TickCounter>(),
                std::ptr::null_mut::<JSHeapBroker>(),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<ObserveNodeManager>()
            )
        );
        let mut r = ReplaceWithValueReducer::new(graph_reducer as *mut AdvancedReducerEditor);
        AdvancedReducer::replace_with_value(
            &raw mut r.base,
            node,
            replacement,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"use_effect->InputAt(0)".as_ptr(),
                &raw const start,
                &Node::input_at(use_effect, 0),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        338,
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        339,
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
                c"3".as_ptr(),
                c"start->UseCount()".as_ptr(),
                &3,
                &Node::use_count(start),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        340,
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
                c"replacement->UseCount()".as_ptr(),
                &0,
                &Node::use_count(replacement),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        341,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<UnorderedElementsAreMatcher<TupleNodePtrNodeNode_4>>::call::<
                NodeUses,
                UnorderedElementsAreMatcher<TupleNodePtrNodeNode_4>,
                3,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<UnorderedElementsAreMatcher<TupleNodePtrNodeNode_4>>(
                    unordered_elements_are_node_node(use_effect, use_control, node),
                ),
                c"start->uses()".as_ptr(),
                &Node::uses(start),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        343,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_EFFECT_USE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_advanced_reducer_test_replace_with_value_effect_use_test_test_info() {
    *ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_EFFECT_USE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAdvancedReducerTestReplaceWithValueEffectUseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AdvancedReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReplaceWithValue_EffectUse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    328,
                );
                t_2.live()
            },
            get_type_id_advanced_reducer_test(),
            SuiteApiResolver::<AdvancedReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                328,
            ),
            SuiteApiResolver::<AdvancedReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                328,
            ),
            UniquePtrAdvancedReducerTestReplaceWithValueEffectUseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AdvancedReducerTestReplaceWithValueEffectUseTest>>(TestFactoryImplVtable::<AdvancedReducerTestReplaceWithValueEffectUseTest>::new_advanced_reducer_test_replace_with_value_effect_use_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AdvancedReducerTestReplaceWithValueEffectUseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AdvancedReducerTest::construct(this as *mut AdvancedReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_EFFECT_USE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AdvancedReducerTest::destroy(this as *mut AdvancedReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTestReplaceWithValueEffectUseTestVtable {
    pub destroy: unsafe fn(*mut AdvancedReducerTestReplaceWithValueEffectUseTest),
    pub delete: unsafe fn(*mut AdvancedReducerTestReplaceWithValueEffectUseTest),
    pub set_up: unsafe fn(*mut AdvancedReducerTestReplaceWithValueEffectUseTest),
    pub tear_down: unsafe fn(*mut AdvancedReducerTestReplaceWithValueEffectUseTest),
    pub test_body: unsafe fn(*mut AdvancedReducerTestReplaceWithValueEffectUseTest),
    pub setup: unsafe fn(*mut AdvancedReducerTestReplaceWithValueEffectUseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_EFFECT_USE_TEST_VTABLE: rt::Const<(
    rt::VTable<AdvancedReducerTestReplaceWithValueEffectUseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AdvancedReducerTestReplaceWithValueEffectUseTestVtable {
        destroy: AdvancedReducerTestReplaceWithValueEffectUseTest::destroy,
        delete: |p0| unsafe {
            AdvancedReducerTestReplaceWithValueEffectUseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AdvancedReducerTestReplaceWithValueEffectUseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTestReplaceWithValueControlUse1Test {
    pub base: AdvancedReducerTest,
}

impl AdvancedReducerTestReplaceWithValueControlUse1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            common = CommonOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let start = TFGraph::new_node_2(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::start(common, 1),
        );
        let node = TFGraph::new_node_operator_node(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            MOCK_OP_CONTROL.p(),
            start,
        );
        let success = TFGraph::new_node_operator_node(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::if_success(common),
            node,
        );
        let use_control = TFGraph::new_node_operator_node(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::merge(common, 1),
            success,
        );
        let replacement =
            TFGraph::new_node_2(AdvancedReducerTest::graph(this as *mut AdvancedReducerTest), MOCK_OPERATOR.p());
        rt::object!(
            graph_reducer = GraphReducer::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
                std::ptr::null_mut::<TickCounter>(),
                std::ptr::null_mut::<JSHeapBroker>(),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<ObserveNodeManager>()
            )
        );
        let mut r = ReplaceWithValueReducer::new(graph_reducer as *mut AdvancedReducerEditor);
        AdvancedReducer::replace_with_value(
            &raw mut r.base,
            node,
            replacement,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"use_control->InputAt(0)".as_ptr(),
                &raw const start,
                &Node::input_at(use_control, 0),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        357,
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        358,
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
                c"start->UseCount()".as_ptr(),
                &2,
                &Node::use_count(start),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        359,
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
                c"replacement->UseCount()".as_ptr(),
                &0,
                &Node::use_count(replacement),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        360,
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
                    unordered_elements_are_node(use_control, node),
                ),
                c"start->uses()".as_ptr(),
                &Node::uses(start),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        361,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_CONTROL_USE1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_advanced_reducer_test_replace_with_value_control_use1_test_test_info() {
    *ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_CONTROL_USE1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAdvancedReducerTestReplaceWithValueControlUse1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"AdvancedReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReplaceWithValue_ControlUse1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    347,
                );
                t_2.live()
            },
            get_type_id_advanced_reducer_test(),
            SuiteApiResolver::<AdvancedReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                347,
            ),
            SuiteApiResolver::<AdvancedReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                347,
            ),
            UniquePtrAdvancedReducerTestReplaceWithValueControlUse1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AdvancedReducerTestReplaceWithValueControlUse1Test>>(TestFactoryImplVtable::<AdvancedReducerTestReplaceWithValueControlUse1Test>::new_advanced_reducer_test_replace_with_value_control_use1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AdvancedReducerTestReplaceWithValueControlUse1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AdvancedReducerTest::construct(this as *mut AdvancedReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_CONTROL_USE1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AdvancedReducerTest::destroy(this as *mut AdvancedReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTestReplaceWithValueControlUse1TestVtable {
    pub destroy: unsafe fn(*mut AdvancedReducerTestReplaceWithValueControlUse1Test),
    pub delete: unsafe fn(*mut AdvancedReducerTestReplaceWithValueControlUse1Test),
    pub set_up: unsafe fn(*mut AdvancedReducerTestReplaceWithValueControlUse1Test),
    pub tear_down: unsafe fn(*mut AdvancedReducerTestReplaceWithValueControlUse1Test),
    pub test_body: unsafe fn(*mut AdvancedReducerTestReplaceWithValueControlUse1Test),
    pub setup: unsafe fn(*mut AdvancedReducerTestReplaceWithValueControlUse1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_CONTROL_USE1_TEST_VTABLE: rt::Const<(
    rt::VTable<AdvancedReducerTestReplaceWithValueControlUse1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AdvancedReducerTestReplaceWithValueControlUse1TestVtable {
        destroy: AdvancedReducerTestReplaceWithValueControlUse1Test::destroy,
        delete: |p0| unsafe {
            AdvancedReducerTestReplaceWithValueControlUse1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AdvancedReducerTestReplaceWithValueControlUse1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTestReplaceWithValueControlUse2Test {
    pub base: AdvancedReducerTest,
}

impl AdvancedReducerTestReplaceWithValueControlUse2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            common = CommonOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let start = TFGraph::new_node_2(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::start(common, 1),
        );
        let effect =
            TFGraph::new_node_2(AdvancedReducerTest::graph(this as *mut AdvancedReducerTest), MOCK_OPERATOR.p());
        let dead = TFGraph::new_node_2(AdvancedReducerTest::graph(this as *mut AdvancedReducerTest), MOCK_OPERATOR.p());
        let node = TFGraph::new_node_operator_node(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            MOCK_OP_CONTROL.p(),
            start,
        );
        let success = TFGraph::new_node_operator_node(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::if_success(common),
            node,
        );
        let exception = TFGraph::new_node_node_operator_node(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::if_exception(common),
            effect,
            node,
        );
        let use_control = TFGraph::new_node_operator_node(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::merge(common, 1),
            success,
        );
        let replacement =
            TFGraph::new_node_2(AdvancedReducerTest::graph(this as *mut AdvancedReducerTest), MOCK_OPERATOR.p());
        rt::object!(
            graph_reducer = GraphReducer::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
                AdvancedReducerTest::tick_counter(this as *mut AdvancedReducerTest),
                std::ptr::null_mut::<JSHeapBroker>(),
                dead,
                std::ptr::null_mut::<ObserveNodeManager>()
            )
        );
        let mut r = ReplaceWithValueReducer::new(graph_reducer as *mut AdvancedReducerEditor);
        AdvancedReducer::replace_with_value(
            &raw mut r.base,
            node,
            replacement,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"use_control->InputAt(0)".as_ptr(),
                &raw const start,
                &Node::input_at(use_control, 0),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        378,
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
                c"dead".as_ptr(),
                c"exception->InputAt(1)".as_ptr(),
                &raw const dead,
                &Node::input_at(exception, 1),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        379,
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        380,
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
                c"start->UseCount()".as_ptr(),
                &2,
                &Node::use_count(start),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        381,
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
                c"dead->UseCount()".as_ptr(),
                &1,
                &Node::use_count(dead),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        382,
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
                c"replacement->UseCount()".as_ptr(),
                &0,
                &Node::use_count(replacement),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        383,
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
                    unordered_elements_are_node(use_control, node),
                ),
                c"start->uses()".as_ptr(),
                &Node::uses(start),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        384,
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
                    exception
                )),
                c"dead->uses()".as_ptr(),
                &Node::uses(dead),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        385,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_CONTROL_USE2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_advanced_reducer_test_replace_with_value_control_use2_test_test_info() {
    *ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_CONTROL_USE2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAdvancedReducerTestReplaceWithValueControlUse2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"AdvancedReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReplaceWithValue_ControlUse2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    365,
                );
                t_2.live()
            },
            get_type_id_advanced_reducer_test(),
            SuiteApiResolver::<AdvancedReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                365,
            ),
            SuiteApiResolver::<AdvancedReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                365,
            ),
            UniquePtrAdvancedReducerTestReplaceWithValueControlUse2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AdvancedReducerTestReplaceWithValueControlUse2Test>>(TestFactoryImplVtable::<AdvancedReducerTestReplaceWithValueControlUse2Test>::new_advanced_reducer_test_replace_with_value_control_use2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AdvancedReducerTestReplaceWithValueControlUse2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AdvancedReducerTest::construct(this as *mut AdvancedReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_CONTROL_USE2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AdvancedReducerTest::destroy(this as *mut AdvancedReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTestReplaceWithValueControlUse2TestVtable {
    pub destroy: unsafe fn(*mut AdvancedReducerTestReplaceWithValueControlUse2Test),
    pub delete: unsafe fn(*mut AdvancedReducerTestReplaceWithValueControlUse2Test),
    pub set_up: unsafe fn(*mut AdvancedReducerTestReplaceWithValueControlUse2Test),
    pub tear_down: unsafe fn(*mut AdvancedReducerTestReplaceWithValueControlUse2Test),
    pub test_body: unsafe fn(*mut AdvancedReducerTestReplaceWithValueControlUse2Test),
    pub setup: unsafe fn(*mut AdvancedReducerTestReplaceWithValueControlUse2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_CONTROL_USE2_TEST_VTABLE: rt::Const<(
    rt::VTable<AdvancedReducerTestReplaceWithValueControlUse2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AdvancedReducerTestReplaceWithValueControlUse2TestVtable {
        destroy: AdvancedReducerTestReplaceWithValueControlUse2Test::destroy,
        delete: |p0| unsafe {
            AdvancedReducerTestReplaceWithValueControlUse2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AdvancedReducerTestReplaceWithValueControlUse2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTestReplaceWithValueControlUse3Test {
    pub base: AdvancedReducerTest,
}

impl AdvancedReducerTestReplaceWithValueControlUse3Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            common = CommonOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let start = TFGraph::new_node_2(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::start(common, 1),
        );
        let effect =
            TFGraph::new_node_2(AdvancedReducerTest::graph(this as *mut AdvancedReducerTest), MOCK_OPERATOR.p());
        let dead = TFGraph::new_node_2(AdvancedReducerTest::graph(this as *mut AdvancedReducerTest), MOCK_OPERATOR.p());
        let node = TFGraph::new_node_operator_node(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            MOCK_OP_CONTROL.p(),
            start,
        );
        let success = TFGraph::new_node_operator_node(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::if_success(common),
            node,
        );
        let exception = TFGraph::new_node_node_operator_node(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::if_exception(common),
            effect,
            node,
        );
        let use_control = TFGraph::new_node_operator_node(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::merge(common, 1),
            success,
        );
        let replacement =
            TFGraph::new_node_2(AdvancedReducerTest::graph(this as *mut AdvancedReducerTest), MOCK_OPERATOR.p());
        rt::object!(
            graph_reducer = GraphReducer::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
                AdvancedReducerTest::tick_counter(this as *mut AdvancedReducerTest),
                std::ptr::null_mut::<JSHeapBroker>(),
                dead,
                std::ptr::null_mut::<ObserveNodeManager>()
            )
        );
        let mut r = ReplaceWithValueReducer::new(graph_reducer as *mut AdvancedReducerEditor);
        AdvancedReducer::replace_with_value(
            &raw mut r.base,
            node,
            replacement,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"use_control->InputAt(0)".as_ptr(),
                &raw const start,
                &Node::input_at(use_control, 0),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        402,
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
                c"dead".as_ptr(),
                c"exception->InputAt(1)".as_ptr(),
                &raw const dead,
                &Node::input_at(exception, 1),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        403,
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        404,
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
                c"start->UseCount()".as_ptr(),
                &2,
                &Node::use_count(start),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        405,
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
                c"dead->UseCount()".as_ptr(),
                &1,
                &Node::use_count(dead),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        406,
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
                c"replacement->UseCount()".as_ptr(),
                &0,
                &Node::use_count(replacement),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        407,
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
                    unordered_elements_are_node(use_control, node),
                ),
                c"start->uses()".as_ptr(),
                &Node::uses(start),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        408,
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
                    exception
                )),
                c"dead->uses()".as_ptr(),
                &Node::uses(dead),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        409,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_CONTROL_USE3_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_advanced_reducer_test_replace_with_value_control_use3_test_test_info() {
    *ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_CONTROL_USE3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAdvancedReducerTestReplaceWithValueControlUse3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"AdvancedReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReplaceWithValue_ControlUse3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    389,
                );
                t_2.live()
            },
            get_type_id_advanced_reducer_test(),
            SuiteApiResolver::<AdvancedReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                389,
            ),
            SuiteApiResolver::<AdvancedReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                389,
            ),
            UniquePtrAdvancedReducerTestReplaceWithValueControlUse3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AdvancedReducerTestReplaceWithValueControlUse3Test>>(TestFactoryImplVtable::<AdvancedReducerTestReplaceWithValueControlUse3Test>::new_advanced_reducer_test_replace_with_value_control_use3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AdvancedReducerTestReplaceWithValueControlUse3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AdvancedReducerTest::construct(this as *mut AdvancedReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_CONTROL_USE3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AdvancedReducerTest::destroy(this as *mut AdvancedReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTestReplaceWithValueControlUse3TestVtable {
    pub destroy: unsafe fn(*mut AdvancedReducerTestReplaceWithValueControlUse3Test),
    pub delete: unsafe fn(*mut AdvancedReducerTestReplaceWithValueControlUse3Test),
    pub set_up: unsafe fn(*mut AdvancedReducerTestReplaceWithValueControlUse3Test),
    pub tear_down: unsafe fn(*mut AdvancedReducerTestReplaceWithValueControlUse3Test),
    pub test_body: unsafe fn(*mut AdvancedReducerTestReplaceWithValueControlUse3Test),
    pub setup: unsafe fn(*mut AdvancedReducerTestReplaceWithValueControlUse3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_CONTROL_USE3_TEST_VTABLE: rt::Const<(
    rt::VTable<AdvancedReducerTestReplaceWithValueControlUse3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AdvancedReducerTestReplaceWithValueControlUse3TestVtable {
        destroy: AdvancedReducerTestReplaceWithValueControlUse3Test::destroy,
        delete: |p0| unsafe {
            AdvancedReducerTestReplaceWithValueControlUse3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AdvancedReducerTestReplaceWithValueControlUse3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
    pub graph: TFGraph,
    pub tick_counter: TickCounter,
}

impl GraphReducerTest {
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
        *(this as *mut *const rt::Table) = &raw const GRAPH_REDUCER_TEST_VTABLE.0.0.slots as *const rt::Table;
        TFGraph::construct(
            &raw mut (*this).graph,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        (*this).tick_counter = TickCounter::new();
    }

    #[inline]
    pub unsafe fn set_up_test_suite() { DefaultValue::<Reduction>::set(Reducer::no_change()); }

    #[inline]
    pub unsafe fn tear_down_test_suite() { DefaultValue::<Reduction>::clear(); }

    #[inline]
    pub unsafe fn reduce_node(this: *mut Self, node: *mut Node, r: *mut Reducer) {
        rt::object!(
            reducer = GraphReducer::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                Self::graph(this),
                Self::tick_counter(this),
                std::ptr::null_mut::<JSHeapBroker>(),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<ObserveNodeManager>()
            )
        );
        GraphReducer::add_reducer(reducer, r);
        GraphReducer::reduce_node(reducer, node);
    }

    #[inline]
    pub unsafe fn reduce_node_with_r2(this: *mut Self, node: *mut Node, r1: *mut Reducer, r2: *mut Reducer) {
        rt::object!(
            reducer = GraphReducer::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                Self::graph(this),
                Self::tick_counter(this),
                std::ptr::null_mut::<JSHeapBroker>(),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<ObserveNodeManager>()
            )
        );
        GraphReducer::add_reducer(reducer, r1);
        GraphReducer::add_reducer(reducer, r2);
        GraphReducer::reduce_node(reducer, node);
    }

    #[inline]
    pub unsafe fn reduce_node_with_r2_and_r3(
        this: *mut Self,
        node: *mut Node,
        r1: *mut Reducer,
        r2: *mut Reducer,
        r3: *mut Reducer,
    ) {
        rt::object!(
            reducer = GraphReducer::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                Self::graph(this),
                Self::tick_counter(this),
                std::ptr::null_mut::<JSHeapBroker>(),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<ObserveNodeManager>()
            )
        );
        GraphReducer::add_reducer(reducer, r1);
        GraphReducer::add_reducer(reducer, r2);
        GraphReducer::add_reducer(reducer, r3);
        GraphReducer::reduce_node(reducer, node);
    }

    #[inline]
    pub unsafe fn reduce_graph(this: *mut Self, r1: *mut Reducer) {
        rt::object!(
            reducer = GraphReducer::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                Self::graph(this),
                Self::tick_counter(this),
                std::ptr::null_mut::<JSHeapBroker>(),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<ObserveNodeManager>()
            )
        );
        GraphReducer::add_reducer(reducer, r1);
        GraphReducer::reduce_graph(reducer);
    }

    #[inline]
    pub unsafe fn reduce_graph_with_r2(this: *mut Self, r1: *mut Reducer, r2: *mut Reducer) {
        rt::object!(
            reducer = GraphReducer::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                Self::graph(this),
                Self::tick_counter(this),
                std::ptr::null_mut::<JSHeapBroker>(),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<ObserveNodeManager>()
            )
        );
        GraphReducer::add_reducer(reducer, r1);
        GraphReducer::add_reducer(reducer, r2);
        GraphReducer::reduce_graph(reducer);
    }

    #[inline]
    pub unsafe fn reduce_graph_with_r2_and_r3(this: *mut Self, r1: *mut Reducer, r2: *mut Reducer, r3: *mut Reducer) {
        rt::object!(
            reducer = GraphReducer::construct(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ),
                Self::graph(this),
                Self::tick_counter(this),
                std::ptr::null_mut::<JSHeapBroker>(),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<ObserveNodeManager>()
            )
        );
        GraphReducer::add_reducer(reducer, r1);
        GraphReducer::add_reducer(reducer, r2);
        GraphReducer::add_reducer(reducer, r3);
        GraphReducer::reduce_graph(reducer);
    }

    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut TFGraph { &raw mut (*this).graph }

    #[inline]
    pub unsafe fn tick_counter(this: *mut Self) -> *mut TickCounter { &raw mut (*this).tick_counter }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestVtable {
    pub destroy: unsafe fn(*mut GraphReducerTest),
    pub delete: unsafe fn(*mut GraphReducerTest),
    pub set_up: unsafe fn(*mut GraphReducerTest),
    pub tear_down: unsafe fn(*mut GraphReducerTest),
    pub test_body: unsafe fn(*mut GraphReducerTest),
    pub setup: unsafe fn(*mut GraphReducerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_REDUCER_TEST_VTABLE: rt::Const<(rt::VTable<GraphReducerTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphReducerTestVtable {
        destroy: GraphReducerTest::destroy,
        delete: |p0| unsafe {
            GraphReducerTest::destroy(p0);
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
pub struct GraphReducerTestNodeIsDeadAfterReplaceTest {
    pub base: GraphReducerTest,
}

impl GraphReducerTestNodeIsDeadAfterReplaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = StrictMock::<MockReducer>::construct());
        let node0 =
            TFGraph::new_node_2(GraphReducerTest::graph(this as *mut GraphReducerTest), OP_A0.p() as *const Operator);
        let node1 = TFGraph::new_node_operator_node(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            OP_A1.p() as *const Operator,
            node0,
        );
        let node2 = TFGraph::new_node_operator_node(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            OP_A1.p() as *const Operator,
            node0,
        );
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, MockSpec_3);
            let mut t_3 = rt::room!(ReturnAction<Reduction>);
            rt::temp!(t_4, OnceAction_2);
            MockReducer::gmock_reduce(t_2.p(), r as *mut MockReducer, {
                <Matcher<*mut Node>>::construct_from_value(t.p(), node0);
                t.live()
            });
            TypedExpectation_13::will_once(
                MockSpec_3::internal_expected_at::<tuple<*mut Node>, function_3<*mut Node, Reduction>>(
                    MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                    484,
                    c"r".as_ptr(),
                    c"Reduce(node0)".as_ptr(),
                ),
                {
                    ReturnAction::<Reduction>::to_fn_once_action::<function_3<*mut Node, Reduction>>(t_4.p(), {
                        t_3 = return_::<Reduction>(Reducer::no_change());
                        &raw mut t_3
                    });
                    t_4.live()
                },
            );
        }
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, MockSpec_3);
            let mut t_3 = rt::room!(ReturnAction<Reduction>);
            rt::temp!(t_4, OnceAction_2);
            MockReducer::gmock_reduce(t_2.p(), r as *mut MockReducer, {
                <Matcher<*mut Node>>::construct_from_value(t.p(), node1);
                t.live()
            });
            TypedExpectation_13::will_once(
                MockSpec_3::internal_expected_at::<tuple<*mut Node>, function_3<*mut Node, Reduction>>(
                    MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                    485,
                    c"r".as_ptr(),
                    c"Reduce(node1)".as_ptr(),
                ),
                {
                    ReturnAction::<Reduction>::to_fn_once_action::<function_3<*mut Node, Reduction>>(t_4.p(), {
                        t_3 = return_::<Reduction>(Reducer::replace(node2));
                        &raw mut t_3
                    });
                    t_4.live()
                },
            );
        }
        GraphReducerTest::reduce_node(this as *mut GraphReducerTest, node1, r as *mut Reducer);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Node::is_dead(node0)),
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
                            __data: c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        487,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node0->IsDead()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Node::is_dead(node1)),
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
                            __data: c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        488,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node1->IsDead()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Node::is_dead(node2)),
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
                            __data: c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        489,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node2->IsDead()".as_ptr(),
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

pub static GRAPH_REDUCER_TEST_NODE_IS_DEAD_AFTER_REPLACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_node_is_dead_after_replace_test_test_info() {
    *GRAPH_REDUCER_TEST_NODE_IS_DEAD_AFTER_REPLACE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGraphReducerTestNodeIsDeadAfterReplaceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NodeIsDeadAfterReplace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    479,
                );
                t_2.live()
            },
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                479,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                479,
            ),
            UniquePtrGraphReducerTestNodeIsDeadAfterReplaceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GraphReducerTestNodeIsDeadAfterReplaceTest>>(TestFactoryImplVtable::<GraphReducerTestNodeIsDeadAfterReplaceTest>::new_graph_reducer_test_node_is_dead_after_replace_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTestNodeIsDeadAfterReplaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphReducerTest::construct(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_REDUCER_TEST_NODE_IS_DEAD_AFTER_REPLACE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphReducerTest::destroy(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestNodeIsDeadAfterReplaceTestVtable {
    pub destroy: unsafe fn(*mut GraphReducerTestNodeIsDeadAfterReplaceTest),
    pub delete: unsafe fn(*mut GraphReducerTestNodeIsDeadAfterReplaceTest),
    pub set_up: unsafe fn(*mut GraphReducerTestNodeIsDeadAfterReplaceTest),
    pub tear_down: unsafe fn(*mut GraphReducerTestNodeIsDeadAfterReplaceTest),
    pub test_body: unsafe fn(*mut GraphReducerTestNodeIsDeadAfterReplaceTest),
    pub setup: unsafe fn(*mut GraphReducerTestNodeIsDeadAfterReplaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_REDUCER_TEST_NODE_IS_DEAD_AFTER_REPLACE_TEST_VTABLE: rt::Const<(
    rt::VTable<GraphReducerTestNodeIsDeadAfterReplaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphReducerTestNodeIsDeadAfterReplaceTestVtable {
        destroy: GraphReducerTestNodeIsDeadAfterReplaceTest::destroy,
        delete: |p0| unsafe {
            GraphReducerTestNodeIsDeadAfterReplaceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GraphReducerTestNodeIsDeadAfterReplaceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestReduceOnceForEveryReducerTest {
    pub base: GraphReducerTest,
}

impl GraphReducerTestReduceOnceForEveryReducerTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r1 = StrictMock::<MockReducer>::construct());
        rt::object!(r2 = StrictMock::<MockReducer>::construct());
        let node0 =
            TFGraph::new_node_2(GraphReducerTest::graph(this as *mut GraphReducerTest), OP_A0.p() as *const Operator);
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, MockSpec_3);
            MockReducer::gmock_reduce(t_2.p(), r1 as *mut MockReducer, {
                <Matcher<*mut Node>>::construct_from_value(t.p(), node0);
                t.live()
            });
            MockSpec_3::internal_expected_at::<tuple<*mut Node>, function_3<*mut Node, Reduction>>(
                MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                496,
                c"r1".as_ptr(),
                c"Reduce(node0)".as_ptr(),
            );
        }
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, MockSpec_3);
            MockReducer::gmock_reduce(t_2.p(), r2 as *mut MockReducer, {
                <Matcher<*mut Node>>::construct_from_value(t.p(), node0);
                t.live()
            });
            MockSpec_3::internal_expected_at::<tuple<*mut Node>, function_3<*mut Node, Reduction>>(
                MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                497,
                c"r2".as_ptr(),
                c"Reduce(node0)".as_ptr(),
            );
        }
        GraphReducerTest::reduce_node_with_r2(
            this as *mut GraphReducerTest,
            node0,
            r1 as *mut Reducer,
            r2 as *mut Reducer,
        );
    }
}

pub static GRAPH_REDUCER_TEST_REDUCE_ONCE_FOR_EVERY_REDUCER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_reduce_once_for_every_reducer_test_test_info() {
    *GRAPH_REDUCER_TEST_REDUCE_ONCE_FOR_EVERY_REDUCER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGraphReducerTestReduceOnceForEveryReducerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReduceOnceForEveryReducer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    493,
                );
                t_2.live()
            },
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                493,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                493,
            ),
            UniquePtrGraphReducerTestReduceOnceForEveryReducerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GraphReducerTestReduceOnceForEveryReducerTest>>(TestFactoryImplVtable::<GraphReducerTestReduceOnceForEveryReducerTest>::new_graph_reducer_test_reduce_once_for_every_reducer_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTestReduceOnceForEveryReducerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphReducerTest::construct(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_REDUCER_TEST_REDUCE_ONCE_FOR_EVERY_REDUCER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphReducerTest::destroy(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestReduceOnceForEveryReducerTestVtable {
    pub destroy: unsafe fn(*mut GraphReducerTestReduceOnceForEveryReducerTest),
    pub delete: unsafe fn(*mut GraphReducerTestReduceOnceForEveryReducerTest),
    pub set_up: unsafe fn(*mut GraphReducerTestReduceOnceForEveryReducerTest),
    pub tear_down: unsafe fn(*mut GraphReducerTestReduceOnceForEveryReducerTest),
    pub test_body: unsafe fn(*mut GraphReducerTestReduceOnceForEveryReducerTest),
    pub setup: unsafe fn(*mut GraphReducerTestReduceOnceForEveryReducerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_REDUCER_TEST_REDUCE_ONCE_FOR_EVERY_REDUCER_TEST_VTABLE: rt::Const<(
    rt::VTable<GraphReducerTestReduceOnceForEveryReducerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphReducerTestReduceOnceForEveryReducerTestVtable {
        destroy: GraphReducerTestReduceOnceForEveryReducerTest::destroy,
        delete: |p0| unsafe {
            GraphReducerTestReduceOnceForEveryReducerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GraphReducerTestReduceOnceForEveryReducerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestReduceAgainAfterChangedTest {
    pub base: GraphReducerTest,
}

impl GraphReducerTestReduceAgainAfterChangedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(Sequence, s1 = Sequence::new());
        rt::scoped!(Sequence, s2 = Sequence::new());
        rt::scoped!(Sequence, s3 = Sequence::new());
        rt::object!(r1 = StrictMock::<MockReducer>::construct());
        rt::object!(r2 = StrictMock::<MockReducer>::construct());
        rt::object!(r3 = StrictMock::<MockReducer>::construct());
        let node0 =
            TFGraph::new_node_2(GraphReducerTest::graph(this as *mut GraphReducerTest), OP_A0.p() as *const Operator);
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, MockSpec_3);
            MockReducer::gmock_reduce(t_2.p(), r1 as *mut MockReducer, {
                <Matcher<*mut Node>>::construct_from_value(t.p(), node0);
                t.live()
            });
            MockSpec_3::internal_expected_at::<tuple<*mut Node>, function_3<*mut Node, Reduction>>(
                MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                506,
                c"r1".as_ptr(),
                c"Reduce(node0)".as_ptr(),
            );
        }
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, MockSpec_3);
            MockReducer::gmock_reduce(t_2.p(), r2 as *mut MockReducer, {
                <Matcher<*mut Node>>::construct_from_value(t.p(), node0);
                t.live()
            });
            MockSpec_3::internal_expected_at::<tuple<*mut Node>, function_3<*mut Node, Reduction>>(
                MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                507,
                c"r2".as_ptr(),
                c"Reduce(node0)".as_ptr(),
            );
        }
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, MockSpec_3);
            let mut t_3 = rt::room!(ReturnAction<Reduction>);
            rt::temp!(t_4, OnceAction_2);
            MockReducer::gmock_reduce(t_2.p(), r3 as *mut MockReducer, {
                <Matcher<*mut Node>>::construct_from_value(t.p(), node0);
                t.live()
            });
            TypedExpectation_13::will_once(
                TypedExpectation_13::in_sequence_with_s2_and_s3(
                    MockSpec_3::internal_expected_at::<tuple<*mut Node>, function_3<*mut Node, Reduction>>(
                        MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        508,
                        c"r3".as_ptr(),
                        c"Reduce(node0)".as_ptr(),
                    ),
                    &raw const s1,
                    &raw const s2,
                    &raw const s3,
                ),
                {
                    ReturnAction::<Reduction>::to_fn_once_action::<function_3<*mut Node, Reduction>>(t_4.p(), {
                        t_3 = return_::<Reduction>(Reducer::changed(node0));
                        &raw mut t_3
                    });
                    t_4.live()
                },
            );
        }
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, MockSpec_3);
            MockReducer::gmock_reduce(t_2.p(), r1 as *mut MockReducer, {
                <Matcher<*mut Node>>::construct_from_value(t.p(), node0);
                t.live()
            });
            TypedExpectation_13::in_sequence(
                MockSpec_3::internal_expected_at::<tuple<*mut Node>, function_3<*mut Node, Reduction>>(
                    MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                    510,
                    c"r1".as_ptr(),
                    c"Reduce(node0)".as_ptr(),
                ),
                &raw const s1,
            );
        }
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, MockSpec_3);
            MockReducer::gmock_reduce(t_2.p(), r2 as *mut MockReducer, {
                <Matcher<*mut Node>>::construct_from_value(t.p(), node0);
                t.live()
            });
            TypedExpectation_13::in_sequence(
                MockSpec_3::internal_expected_at::<tuple<*mut Node>, function_3<*mut Node, Reduction>>(
                    MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                    511,
                    c"r2".as_ptr(),
                    c"Reduce(node0)".as_ptr(),
                ),
                &raw const s2,
            );
        }
        GraphReducerTest::reduce_node_with_r2_and_r3(
            this as *mut GraphReducerTest,
            node0,
            r1 as *mut Reducer,
            r2 as *mut Reducer,
            r3 as *mut Reducer,
        );
    }
}

pub static GRAPH_REDUCER_TEST_REDUCE_AGAIN_AFTER_CHANGED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_reduce_again_after_changed_test_test_info() {
    *GRAPH_REDUCER_TEST_REDUCE_AGAIN_AFTER_CHANGED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGraphReducerTestReduceAgainAfterChangedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReduceAgainAfterChanged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    502,
                );
                t_2.live()
            },
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                502,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                502,
            ),
            UniquePtrGraphReducerTestReduceAgainAfterChangedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GraphReducerTestReduceAgainAfterChangedTest>>(TestFactoryImplVtable::<GraphReducerTestReduceAgainAfterChangedTest>::new_graph_reducer_test_reduce_again_after_changed_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTestReduceAgainAfterChangedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphReducerTest::construct(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_REDUCER_TEST_REDUCE_AGAIN_AFTER_CHANGED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphReducerTest::destroy(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestReduceAgainAfterChangedTestVtable {
    pub destroy: unsafe fn(*mut GraphReducerTestReduceAgainAfterChangedTest),
    pub delete: unsafe fn(*mut GraphReducerTestReduceAgainAfterChangedTest),
    pub set_up: unsafe fn(*mut GraphReducerTestReduceAgainAfterChangedTest),
    pub tear_down: unsafe fn(*mut GraphReducerTestReduceAgainAfterChangedTest),
    pub test_body: unsafe fn(*mut GraphReducerTestReduceAgainAfterChangedTest),
    pub setup: unsafe fn(*mut GraphReducerTestReduceAgainAfterChangedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_REDUCER_TEST_REDUCE_AGAIN_AFTER_CHANGED_TEST_VTABLE: rt::Const<(
    rt::VTable<GraphReducerTestReduceAgainAfterChangedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphReducerTestReduceAgainAfterChangedTestVtable {
        destroy: GraphReducerTestReduceAgainAfterChangedTest::destroy,
        delete: |p0| unsafe {
            GraphReducerTestReduceAgainAfterChangedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GraphReducerTestReduceAgainAfterChangedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestReduceGraphFromEnd1Test {
    pub base: GraphReducerTest,
}

impl GraphReducerTestReduceGraphFromEnd1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r1 = StrictMock::<MockReducer>::construct());
        let n =
            TFGraph::new_node_2(GraphReducerTest::graph(this as *mut GraphReducerTest), OP_A0.p() as *const Operator);
        let end = TFGraph::new_node_operator_node(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            OP_A1.p() as *const Operator,
            n,
        );
        TFGraph::set_end(GraphReducerTest::graph(this as *mut GraphReducerTest), end);
        let _s = rt::scoped(Sequence::new());
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, MockSpec_3);
            MockReducer::gmock_reduce(t_2.p(), r1 as *mut MockReducer, {
                <Matcher<*mut Node>>::construct_from_value(t.p(), n);
                t.live()
            });
            MockSpec_3::internal_expected_at::<tuple<*mut Node>, function_3<*mut Node, Reduction>>(
                MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                522,
                c"r1".as_ptr(),
                c"Reduce(n)".as_ptr(),
            );
        }
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, MockSpec_3);
            MockReducer::gmock_reduce(t_2.p(), r1 as *mut MockReducer, {
                <Matcher<*mut Node>>::construct_from_value(t.p(), end);
                t.live()
            });
            MockSpec_3::internal_expected_at::<tuple<*mut Node>, function_3<*mut Node, Reduction>>(
                MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                523,
                c"r1".as_ptr(),
                c"Reduce(end)".as_ptr(),
            );
        }
        GraphReducerTest::reduce_graph(this as *mut GraphReducerTest, r1 as *mut Reducer);
    }
}

pub static GRAPH_REDUCER_TEST_REDUCE_GRAPH_FROM_END1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_reduce_graph_from_end1_test_test_info() {
    *GRAPH_REDUCER_TEST_REDUCE_GRAPH_FROM_END1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGraphReducerTestReduceGraphFromEnd1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReduceGraphFromEnd1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    516,
                );
                t_2.live()
            },
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                516,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                516,
            ),
            UniquePtrGraphReducerTestReduceGraphFromEnd1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GraphReducerTestReduceGraphFromEnd1Test>>(TestFactoryImplVtable::<GraphReducerTestReduceGraphFromEnd1Test>::new_graph_reducer_test_reduce_graph_from_end1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTestReduceGraphFromEnd1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphReducerTest::construct(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_REDUCER_TEST_REDUCE_GRAPH_FROM_END1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphReducerTest::destroy(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestReduceGraphFromEnd1TestVtable {
    pub destroy: unsafe fn(*mut GraphReducerTestReduceGraphFromEnd1Test),
    pub delete: unsafe fn(*mut GraphReducerTestReduceGraphFromEnd1Test),
    pub set_up: unsafe fn(*mut GraphReducerTestReduceGraphFromEnd1Test),
    pub tear_down: unsafe fn(*mut GraphReducerTestReduceGraphFromEnd1Test),
    pub test_body: unsafe fn(*mut GraphReducerTestReduceGraphFromEnd1Test),
    pub setup: unsafe fn(*mut GraphReducerTestReduceGraphFromEnd1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_REDUCER_TEST_REDUCE_GRAPH_FROM_END1_TEST_VTABLE: rt::Const<(
    rt::VTable<GraphReducerTestReduceGraphFromEnd1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphReducerTestReduceGraphFromEnd1TestVtable {
        destroy: GraphReducerTestReduceGraphFromEnd1Test::destroy,
        delete: |p0| unsafe {
            GraphReducerTestReduceGraphFromEnd1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GraphReducerTestReduceGraphFromEnd1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestReduceGraphFromEnd2Test {
    pub base: GraphReducerTest,
}

impl GraphReducerTestReduceGraphFromEnd2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r1 = StrictMock::<MockReducer>::construct());
        let n1 =
            TFGraph::new_node_2(GraphReducerTest::graph(this as *mut GraphReducerTest), OP_A0.p() as *const Operator);
        let n2 = TFGraph::new_node_operator_node(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            OP_A1.p() as *const Operator,
            n1,
        );
        let n3 = TFGraph::new_node_operator_node(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            OP_A1.p() as *const Operator,
            n1,
        );
        let end = TFGraph::new_node_node_operator_node(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            OP_A2.p() as *const Operator,
            n2,
            n3,
        );
        TFGraph::set_end(GraphReducerTest::graph(this as *mut GraphReducerTest), end);
        rt::scoped!(Sequence, s1 = Sequence::new());
        rt::scoped!(Sequence, s2 = Sequence::new());
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, MockSpec_3);
            MockReducer::gmock_reduce(t_2.p(), r1 as *mut MockReducer, {
                <Matcher<*mut Node>>::construct_from_value(t.p(), n1);
                t.live()
            });
            TypedExpectation_13::in_sequence_with_s2(
                MockSpec_3::internal_expected_at::<tuple<*mut Node>, function_3<*mut Node, Reduction>>(
                    MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                    536,
                    c"r1".as_ptr(),
                    c"Reduce(n1)".as_ptr(),
                ),
                &raw const s1,
                &raw const s2,
            );
        }
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, MockSpec_3);
            MockReducer::gmock_reduce(t_2.p(), r1 as *mut MockReducer, {
                <Matcher<*mut Node>>::construct_from_value(t.p(), n2);
                t.live()
            });
            TypedExpectation_13::in_sequence(
                MockSpec_3::internal_expected_at::<tuple<*mut Node>, function_3<*mut Node, Reduction>>(
                    MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                    537,
                    c"r1".as_ptr(),
                    c"Reduce(n2)".as_ptr(),
                ),
                &raw const s1,
            );
        }
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, MockSpec_3);
            MockReducer::gmock_reduce(t_2.p(), r1 as *mut MockReducer, {
                <Matcher<*mut Node>>::construct_from_value(t.p(), n3);
                t.live()
            });
            TypedExpectation_13::in_sequence(
                MockSpec_3::internal_expected_at::<tuple<*mut Node>, function_3<*mut Node, Reduction>>(
                    MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                    538,
                    c"r1".as_ptr(),
                    c"Reduce(n3)".as_ptr(),
                ),
                &raw const s2,
            );
        }
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, MockSpec_3);
            MockReducer::gmock_reduce(t_2.p(), r1 as *mut MockReducer, {
                <Matcher<*mut Node>>::construct_from_value(t.p(), end);
                t.live()
            });
            TypedExpectation_13::in_sequence_with_s2(
                MockSpec_3::internal_expected_at::<tuple<*mut Node>, function_3<*mut Node, Reduction>>(
                    MockSpec_3::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                    539,
                    c"r1".as_ptr(),
                    c"Reduce(end)".as_ptr(),
                ),
                &raw const s1,
                &raw const s2,
            );
        }
        GraphReducerTest::reduce_graph(this as *mut GraphReducerTest, r1 as *mut Reducer);
    }
}

pub static GRAPH_REDUCER_TEST_REDUCE_GRAPH_FROM_END2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_reduce_graph_from_end2_test_test_info() {
    *GRAPH_REDUCER_TEST_REDUCE_GRAPH_FROM_END2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGraphReducerTestReduceGraphFromEnd2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReduceGraphFromEnd2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    528,
                );
                t_2.live()
            },
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                528,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                528,
            ),
            UniquePtrGraphReducerTestReduceGraphFromEnd2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GraphReducerTestReduceGraphFromEnd2Test>>(TestFactoryImplVtable::<GraphReducerTestReduceGraphFromEnd2Test>::new_graph_reducer_test_reduce_graph_from_end2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTestReduceGraphFromEnd2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphReducerTest::construct(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_REDUCER_TEST_REDUCE_GRAPH_FROM_END2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphReducerTest::destroy(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestReduceGraphFromEnd2TestVtable {
    pub destroy: unsafe fn(*mut GraphReducerTestReduceGraphFromEnd2Test),
    pub delete: unsafe fn(*mut GraphReducerTestReduceGraphFromEnd2Test),
    pub set_up: unsafe fn(*mut GraphReducerTestReduceGraphFromEnd2Test),
    pub tear_down: unsafe fn(*mut GraphReducerTestReduceGraphFromEnd2Test),
    pub test_body: unsafe fn(*mut GraphReducerTestReduceGraphFromEnd2Test),
    pub setup: unsafe fn(*mut GraphReducerTestReduceGraphFromEnd2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_REDUCER_TEST_REDUCE_GRAPH_FROM_END2_TEST_VTABLE: rt::Const<(
    rt::VTable<GraphReducerTestReduceGraphFromEnd2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphReducerTestReduceGraphFromEnd2TestVtable {
        destroy: GraphReducerTestReduceGraphFromEnd2Test::destroy,
        delete: |p0| unsafe {
            GraphReducerTestReduceGraphFromEnd2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GraphReducerTestReduceGraphFromEnd2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestReduceInPlace1Test {
    pub base: GraphReducerTest,
}

impl GraphReducerTestReduceInPlace1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let n1 =
            TFGraph::new_node_2(GraphReducerTest::graph(this as *mut GraphReducerTest), OP_A0.p() as *const Operator);
        let end = TFGraph::new_node_operator_node(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            OP_A1.p() as *const Operator,
            n1,
        );
        TFGraph::set_end(GraphReducerTest::graph(this as *mut GraphReducerTest), end);
        // Tests A* => B* with in-place updates.
        let mut r = InPlaceABReducer::new();
        for _ in 0..3i32 {
            let before = TFGraph::node_count(GraphReducerTest::graph(this as *mut GraphReducerTest));
            GraphReducerTest::reduce_graph(this as *mut GraphReducerTest, &raw mut r as *mut Reducer);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"before".as_ptr(),
                    c"graph()->NodeCount()".as_ptr(),
                    &raw const before,
                    &TFGraph::node_count(GraphReducerTest::graph(this as *mut GraphReducerTest)),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            554,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                    &raw mut gtest_ar,
                    c"&kOpB0".as_ptr(),
                    c"n1->op()".as_ptr(),
                    &OP_B0.p(),
                    &Node::op(n1),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            555,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                    &raw mut gtest_ar,
                    c"&kOpB1".as_ptr(),
                    c"end->op()".as_ptr(),
                    &OP_B1.p(),
                    &Node::op(end),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            556,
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
                    c"end->InputAt(0)".as_ptr(),
                    &raw const n1,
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            557,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static GRAPH_REDUCER_TEST_REDUCE_IN_PLACE1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_reduce_in_place1_test_test_info() {
    *GRAPH_REDUCER_TEST_REDUCE_IN_PLACE1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGraphReducerTestReduceInPlace1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReduceInPlace1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    544,
                );
                t_2.live()
            },
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                544,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                544,
            ),
            UniquePtrGraphReducerTestReduceInPlace1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GraphReducerTestReduceInPlace1Test>>(TestFactoryImplVtable::<GraphReducerTestReduceInPlace1Test>::new_graph_reducer_test_reduce_in_place1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTestReduceInPlace1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphReducerTest::construct(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_REDUCER_TEST_REDUCE_IN_PLACE1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphReducerTest::destroy(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestReduceInPlace1TestVtable {
    pub destroy: unsafe fn(*mut GraphReducerTestReduceInPlace1Test),
    pub delete: unsafe fn(*mut GraphReducerTestReduceInPlace1Test),
    pub set_up: unsafe fn(*mut GraphReducerTestReduceInPlace1Test),
    pub tear_down: unsafe fn(*mut GraphReducerTestReduceInPlace1Test),
    pub test_body: unsafe fn(*mut GraphReducerTestReduceInPlace1Test),
    pub setup: unsafe fn(*mut GraphReducerTestReduceInPlace1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_REDUCER_TEST_REDUCE_IN_PLACE1_TEST_VTABLE: rt::Const<(
    rt::VTable<GraphReducerTestReduceInPlace1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphReducerTestReduceInPlace1TestVtable {
        destroy: GraphReducerTestReduceInPlace1Test::destroy,
        delete: |p0| unsafe {
            GraphReducerTestReduceInPlace1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GraphReducerTestReduceInPlace1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestReduceInPlace2Test {
    pub base: GraphReducerTest,
}

impl GraphReducerTestReduceInPlace2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let n1 =
            TFGraph::new_node_2(GraphReducerTest::graph(this as *mut GraphReducerTest), OP_A0.p() as *const Operator);
        let n2 = TFGraph::new_node_operator_node(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            OP_A1.p() as *const Operator,
            n1,
        );
        let n3 = TFGraph::new_node_operator_node(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            OP_A1.p() as *const Operator,
            n1,
        );
        let end = TFGraph::new_node_node_operator_node(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            OP_A2.p() as *const Operator,
            n2,
            n3,
        );
        TFGraph::set_end(GraphReducerTest::graph(this as *mut GraphReducerTest), end);
        // Tests A* => B* with in-place updates.
        let mut r = InPlaceABReducer::new();
        for _ in 0..3i32 {
            let before = TFGraph::node_count(GraphReducerTest::graph(this as *mut GraphReducerTest));
            GraphReducerTest::reduce_graph(this as *mut GraphReducerTest, &raw mut r as *mut Reducer);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"before".as_ptr(),
                    c"graph()->NodeCount()".as_ptr(),
                    &raw const before,
                    &TFGraph::node_count(GraphReducerTest::graph(this as *mut GraphReducerTest)),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            574,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                    &raw mut gtest_ar,
                    c"&kOpB0".as_ptr(),
                    c"n1->op()".as_ptr(),
                    &OP_B0.p(),
                    &Node::op(n1),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            575,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                    &raw mut gtest_ar,
                    c"&kOpB1".as_ptr(),
                    c"n2->op()".as_ptr(),
                    &OP_B1.p(),
                    &Node::op(n2),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            576,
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
                    c"n2->InputAt(0)".as_ptr(),
                    &raw const n1,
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            577,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                    &raw mut gtest_ar,
                    c"&kOpB1".as_ptr(),
                    c"n3->op()".as_ptr(),
                    &OP_B1.p(),
                    &Node::op(n3),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            578,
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
                    c"n3->InputAt(0)".as_ptr(),
                    &raw const n1,
                    &Node::input_at(n3, 0),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            579,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                    &raw mut gtest_ar,
                    c"&kOpB2".as_ptr(),
                    c"end->op()".as_ptr(),
                    &OP_B2.p(),
                    &Node::op(end),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            580,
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
                    c"n2".as_ptr(),
                    c"end->InputAt(0)".as_ptr(),
                    &raw const n2,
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            581,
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
                    c"n3".as_ptr(),
                    c"end->InputAt(1)".as_ptr(),
                    &raw const n3,
                    &Node::input_at(end, 1),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            582,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static GRAPH_REDUCER_TEST_REDUCE_IN_PLACE2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_reduce_in_place2_test_test_info() {
    *GRAPH_REDUCER_TEST_REDUCE_IN_PLACE2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGraphReducerTestReduceInPlace2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReduceInPlace2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    562,
                );
                t_2.live()
            },
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                562,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                562,
            ),
            UniquePtrGraphReducerTestReduceInPlace2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GraphReducerTestReduceInPlace2Test>>(TestFactoryImplVtable::<GraphReducerTestReduceInPlace2Test>::new_graph_reducer_test_reduce_in_place2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTestReduceInPlace2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphReducerTest::construct(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_REDUCER_TEST_REDUCE_IN_PLACE2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphReducerTest::destroy(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestReduceInPlace2TestVtable {
    pub destroy: unsafe fn(*mut GraphReducerTestReduceInPlace2Test),
    pub delete: unsafe fn(*mut GraphReducerTestReduceInPlace2Test),
    pub set_up: unsafe fn(*mut GraphReducerTestReduceInPlace2Test),
    pub tear_down: unsafe fn(*mut GraphReducerTestReduceInPlace2Test),
    pub test_body: unsafe fn(*mut GraphReducerTestReduceInPlace2Test),
    pub setup: unsafe fn(*mut GraphReducerTestReduceInPlace2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_REDUCER_TEST_REDUCE_IN_PLACE2_TEST_VTABLE: rt::Const<(
    rt::VTable<GraphReducerTestReduceInPlace2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphReducerTestReduceInPlace2TestVtable {
        destroy: GraphReducerTestReduceInPlace2Test::destroy,
        delete: |p0| unsafe {
            GraphReducerTestReduceInPlace2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GraphReducerTestReduceInPlace2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestReduceNew1Test {
    pub base: GraphReducerTest,
}

impl GraphReducerTestReduceNew1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let n1 =
            TFGraph::new_node_2(GraphReducerTest::graph(this as *mut GraphReducerTest), OP_A0.p() as *const Operator);
        let n2 = TFGraph::new_node_operator_node(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            OP_A1.p() as *const Operator,
            n1,
        );
        let n3 = TFGraph::new_node_operator_node(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            OP_A1.p() as *const Operator,
            n1,
        );
        let end = TFGraph::new_node_node_operator_node(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            OP_A2.p() as *const Operator,
            n2,
            n3,
        );
        TFGraph::set_end(GraphReducerTest::graph(this as *mut GraphReducerTest), end);
        let mut r = NewABReducer::new(GraphReducerTest::graph(this as *mut GraphReducerTest));
        // Tests A* => B* while creating new nodes.
        for i in 0..3i32 {
            let before = TFGraph::node_count(GraphReducerTest::graph(this as *mut GraphReducerTest));
            GraphReducerTest::reduce_graph(this as *mut GraphReducerTest, &raw mut r as *mut Reducer);
            if i == 0 {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    cmp_helper_ne_usize(
                        &raw mut gtest_ar,
                        c"before".as_ptr(),
                        c"graph()->NodeCount()".as_ptr(),
                        &raw const before,
                        &TFGraph::node_count(GraphReducerTest::graph(this as *mut GraphReducerTest)),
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
                                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                600,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            } else {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<usize, usize>(
                        &raw mut gtest_ar,
                        c"before".as_ptr(),
                        c"graph()->NodeCount()".as_ptr(),
                        &raw const before,
                        &TFGraph::node_count(GraphReducerTest::graph(this as *mut GraphReducerTest)),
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
                                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                602,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            let nend = TFGraph::end(GraphReducerTest::graph(this as *mut GraphReducerTest));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_ptr_ptr::<Node>(
                    &raw mut gtest_ar,
                    c"end".as_ptr(),
                    c"nend".as_ptr(),
                    &raw const end,
                    &raw const nend,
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            605,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            let nn2 = Node::input_at(nend, 0);
            let nn3 = Node::input_at(nend, 1);
            let nn1 = Node::input_at(nn2, 0);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"nn1".as_ptr(),
                    c"nn3->InputAt(0)".as_ptr(),
                    &raw const nn1,
                    &Node::input_at(nn3, 0),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            611,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                    &raw mut gtest_ar,
                    c"&kOpB0".as_ptr(),
                    c"nn1->op()".as_ptr(),
                    &OP_B0.p(),
                    &Node::op(nn1),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            613,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                    &raw mut gtest_ar,
                    c"&kOpB1".as_ptr(),
                    c"nn2->op()".as_ptr(),
                    &OP_B1.p(),
                    &Node::op(nn2),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            614,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                    &raw mut gtest_ar,
                    c"&kOpB1".as_ptr(),
                    c"nn3->op()".as_ptr(),
                    &OP_B1.p(),
                    &Node::op(nn3),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            615,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                    &raw mut gtest_ar,
                    c"&kOpB2".as_ptr(),
                    c"nend->op()".as_ptr(),
                    &OP_B2.p(),
                    &Node::op(nend),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            616,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static GRAPH_REDUCER_TEST_REDUCE_NEW1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_reduce_new1_test_test_info() {
    *GRAPH_REDUCER_TEST_REDUCE_NEW1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGraphReducerTestReduceNew1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReduceNew1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    587,
                );
                t_2.live()
            },
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                587,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                587,
            ),
            UniquePtrGraphReducerTestReduceNew1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GraphReducerTestReduceNew1Test>>(
                    TestFactoryImplVtable::<GraphReducerTestReduceNew1Test>::new_graph_reducer_test_reduce_new1_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTestReduceNew1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphReducerTest::construct(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_REDUCER_TEST_REDUCE_NEW1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphReducerTest::destroy(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestReduceNew1TestVtable {
    pub destroy: unsafe fn(*mut GraphReducerTestReduceNew1Test),
    pub delete: unsafe fn(*mut GraphReducerTestReduceNew1Test),
    pub set_up: unsafe fn(*mut GraphReducerTestReduceNew1Test),
    pub tear_down: unsafe fn(*mut GraphReducerTestReduceNew1Test),
    pub test_body: unsafe fn(*mut GraphReducerTestReduceNew1Test),
    pub setup: unsafe fn(*mut GraphReducerTestReduceNew1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_REDUCER_TEST_REDUCE_NEW1_TEST_VTABLE: rt::Const<(rt::VTable<GraphReducerTestReduceNew1TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GraphReducerTestReduceNew1TestVtable {
            destroy: GraphReducerTestReduceNew1Test::destroy,
            delete: |p0| unsafe {
                GraphReducerTestReduceNew1Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: GraphReducerTestReduceNew1Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestWrapping1Test {
    pub base: GraphReducerTest,
}

impl GraphReducerTestWrapping1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let end =
            TFGraph::new_node_2(GraphReducerTest::graph(this as *mut GraphReducerTest), OP_A0.p() as *const Operator);
        TFGraph::set_end(GraphReducerTest::graph(this as *mut GraphReducerTest), end);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"graph()->NodeCount()".as_ptr(),
                &1,
                &TFGraph::node_count(GraphReducerTest::graph(this as *mut GraphReducerTest)),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        624,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut r = A0Wrapper::new(GraphReducerTest::graph(this as *mut GraphReducerTest));
        GraphReducerTest::reduce_graph(this as *mut GraphReducerTest, &raw mut r as *mut Reducer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"graph()->NodeCount()".as_ptr(),
                &2,
                &TFGraph::node_count(GraphReducerTest::graph(this as *mut GraphReducerTest)),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        629,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let nend = TFGraph::end(GraphReducerTest::graph(this as *mut GraphReducerTest));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_ptr::<Node>(
                &raw mut gtest_ar,
                c"end".as_ptr(),
                c"nend".as_ptr(),
                &raw const end,
                &raw const nend,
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        632,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                &raw mut gtest_ar,
                c"&kOpB1".as_ptr(),
                c"nend->op()".as_ptr(),
                &OP_B1.p(),
                &Node::op(nend),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        633,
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
                c"nend->InputCount()".as_ptr(),
                &1,
                &Node::input_count(nend),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        634,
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
                c"end".as_ptr(),
                c"nend->InputAt(0)".as_ptr(),
                &raw const end,
                &Node::input_at(nend, 0),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        635,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GRAPH_REDUCER_TEST_WRAPPING1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_wrapping1_test_test_info() {
    *GRAPH_REDUCER_TEST_WRAPPING1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGraphReducerTestWrapping1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Wrapping1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    621,
                );
                t_2.live()
            },
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                621,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                621,
            ),
            UniquePtrGraphReducerTestWrapping1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GraphReducerTestWrapping1Test>>(
                    TestFactoryImplVtable::<GraphReducerTestWrapping1Test>::new_graph_reducer_test_wrapping1_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTestWrapping1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphReducerTest::construct(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_REDUCER_TEST_WRAPPING1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphReducerTest::destroy(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestWrapping1TestVtable {
    pub destroy: unsafe fn(*mut GraphReducerTestWrapping1Test),
    pub delete: unsafe fn(*mut GraphReducerTestWrapping1Test),
    pub set_up: unsafe fn(*mut GraphReducerTestWrapping1Test),
    pub tear_down: unsafe fn(*mut GraphReducerTestWrapping1Test),
    pub test_body: unsafe fn(*mut GraphReducerTestWrapping1Test),
    pub setup: unsafe fn(*mut GraphReducerTestWrapping1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_REDUCER_TEST_WRAPPING1_TEST_VTABLE: rt::Const<(rt::VTable<GraphReducerTestWrapping1TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GraphReducerTestWrapping1TestVtable {
            destroy: GraphReducerTestWrapping1Test::destroy,
            delete: |p0| unsafe {
                GraphReducerTestWrapping1Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: GraphReducerTestWrapping1Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestWrapping2Test {
    pub base: GraphReducerTest,
}

impl GraphReducerTestWrapping2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let end =
            TFGraph::new_node_2(GraphReducerTest::graph(this as *mut GraphReducerTest), OP_B0.p() as *const Operator);
        TFGraph::set_end(GraphReducerTest::graph(this as *mut GraphReducerTest), end);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"graph()->NodeCount()".as_ptr(),
                &1,
                &TFGraph::node_count(GraphReducerTest::graph(this as *mut GraphReducerTest)),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        642,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut r = B0Wrapper::new(GraphReducerTest::graph(this as *mut GraphReducerTest));
        GraphReducerTest::reduce_graph(this as *mut GraphReducerTest, &raw mut r as *mut Reducer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"3U".as_ptr(),
                c"graph()->NodeCount()".as_ptr(),
                &3,
                &TFGraph::node_count(GraphReducerTest::graph(this as *mut GraphReducerTest)),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        647,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let nend = TFGraph::end(GraphReducerTest::graph(this as *mut GraphReducerTest));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_ptr::<Node>(
                &raw mut gtest_ar,
                c"end".as_ptr(),
                c"nend".as_ptr(),
                &raw const end,
                &raw const nend,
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        650,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                &raw mut gtest_ar,
                c"&kOpC1".as_ptr(),
                c"nend->op()".as_ptr(),
                &OP_C1.p(),
                &Node::op(nend),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        651,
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
                c"nend->InputCount()".as_ptr(),
                &1,
                &Node::input_count(nend),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        652,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let n1 = Node::input_at(nend, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_ptr::<Node>(
                &raw mut gtest_ar,
                c"end".as_ptr(),
                c"n1".as_ptr(),
                &raw const end,
                &raw const n1,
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        655,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                &raw mut gtest_ar,
                c"&kOpC1".as_ptr(),
                c"n1->op()".as_ptr(),
                &OP_C1.p(),
                &Node::op(n1),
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        656,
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        657,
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
                c"end".as_ptr(),
                c"n1->InputAt(0)".as_ptr(),
                &raw const end,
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
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        658,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GRAPH_REDUCER_TEST_WRAPPING2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_wrapping2_test_test_info() {
    *GRAPH_REDUCER_TEST_WRAPPING2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGraphReducerTestWrapping2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Wrapping2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    639,
                );
                t_2.live()
            },
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                639,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                639,
            ),
            UniquePtrGraphReducerTestWrapping2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GraphReducerTestWrapping2Test>>(
                    TestFactoryImplVtable::<GraphReducerTestWrapping2Test>::new_graph_reducer_test_wrapping2_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTestWrapping2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphReducerTest::construct(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_REDUCER_TEST_WRAPPING2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphReducerTest::destroy(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestWrapping2TestVtable {
    pub destroy: unsafe fn(*mut GraphReducerTestWrapping2Test),
    pub delete: unsafe fn(*mut GraphReducerTestWrapping2Test),
    pub set_up: unsafe fn(*mut GraphReducerTestWrapping2Test),
    pub tear_down: unsafe fn(*mut GraphReducerTestWrapping2Test),
    pub test_body: unsafe fn(*mut GraphReducerTestWrapping2Test),
    pub setup: unsafe fn(*mut GraphReducerTestWrapping2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_REDUCER_TEST_WRAPPING2_TEST_VTABLE: rt::Const<(rt::VTable<GraphReducerTestWrapping2TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GraphReducerTestWrapping2TestVtable {
            destroy: GraphReducerTestWrapping2Test::destroy,
            delete: |p0| unsafe {
                GraphReducerTestWrapping2Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: GraphReducerTestWrapping2Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestForwarding1Test {
    pub base: GraphReducerTest,
}

impl GraphReducerTestForwarding1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let n1 =
            TFGraph::new_node_2(GraphReducerTest::graph(this as *mut GraphReducerTest), OP_A0.p() as *const Operator);
        let end = TFGraph::new_node_operator_node(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            OP_A1.p() as *const Operator,
            n1,
        );
        TFGraph::set_end(GraphReducerTest::graph(this as *mut GraphReducerTest), end);
        let mut r = A1Forwarder::new();
        // Tests A1(x) => x
        for _ in 0..3i32 {
            let before = TFGraph::node_count(GraphReducerTest::graph(this as *mut GraphReducerTest));
            GraphReducerTest::reduce_graph(this as *mut GraphReducerTest, &raw mut r as *mut Reducer);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"before".as_ptr(),
                    c"graph()->NodeCount()".as_ptr(),
                    &raw const before,
                    &TFGraph::node_count(GraphReducerTest::graph(this as *mut GraphReducerTest)),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            673,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                    &raw mut gtest_ar,
                    c"&kOpA0".as_ptr(),
                    c"n1->op()".as_ptr(),
                    &OP_A0.p(),
                    &Node::op(n1),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            674,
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
                    c"graph()->end()".as_ptr(),
                    &raw const n1,
                    &TFGraph::end(GraphReducerTest::graph(this as *mut GraphReducerTest)),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            675,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static GRAPH_REDUCER_TEST_FORWARDING1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_forwarding1_test_test_info() {
    *GRAPH_REDUCER_TEST_FORWARDING1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGraphReducerTestForwarding1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Forwarding1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    662,
                );
                t_2.live()
            },
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                662,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                662,
            ),
            UniquePtrGraphReducerTestForwarding1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GraphReducerTestForwarding1Test>>(
                    TestFactoryImplVtable::<GraphReducerTestForwarding1Test>::new_graph_reducer_test_forwarding1_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTestForwarding1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphReducerTest::construct(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_REDUCER_TEST_FORWARDING1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphReducerTest::destroy(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestForwarding1TestVtable {
    pub destroy: unsafe fn(*mut GraphReducerTestForwarding1Test),
    pub delete: unsafe fn(*mut GraphReducerTestForwarding1Test),
    pub set_up: unsafe fn(*mut GraphReducerTestForwarding1Test),
    pub tear_down: unsafe fn(*mut GraphReducerTestForwarding1Test),
    pub test_body: unsafe fn(*mut GraphReducerTestForwarding1Test),
    pub setup: unsafe fn(*mut GraphReducerTestForwarding1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_REDUCER_TEST_FORWARDING1_TEST_VTABLE: rt::Const<(rt::VTable<GraphReducerTestForwarding1TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GraphReducerTestForwarding1TestVtable {
            destroy: GraphReducerTestForwarding1Test::destroy,
            delete: |p0| unsafe {
                GraphReducerTestForwarding1Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: GraphReducerTestForwarding1Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestForwarding2Test {
    pub base: GraphReducerTest,
}

impl GraphReducerTestForwarding2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let n1 =
            TFGraph::new_node_2(GraphReducerTest::graph(this as *mut GraphReducerTest), OP_A0.p() as *const Operator);
        let n2 = TFGraph::new_node_operator_node(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            OP_A1.p() as *const Operator,
            n1,
        );
        let n3 = TFGraph::new_node_operator_node(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            OP_A1.p() as *const Operator,
            n1,
        );
        let end = TFGraph::new_node_node_operator_node(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            OP_A2.p() as *const Operator,
            n2,
            n3,
        );
        TFGraph::set_end(GraphReducerTest::graph(this as *mut GraphReducerTest), end);
        let mut r = A1Forwarder::new();
        // Tests reducing A2(A1(x), A1(y)) => A2(x, y).
        for _ in 0..3i32 {
            let before = TFGraph::node_count(GraphReducerTest::graph(this as *mut GraphReducerTest));
            GraphReducerTest::reduce_graph(this as *mut GraphReducerTest, &raw mut r as *mut Reducer);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"before".as_ptr(),
                    c"graph()->NodeCount()".as_ptr(),
                    &raw const before,
                    &TFGraph::node_count(GraphReducerTest::graph(this as *mut GraphReducerTest)),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            693,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                    &raw mut gtest_ar,
                    c"&kOpA0".as_ptr(),
                    c"n1->op()".as_ptr(),
                    &OP_A0.p(),
                    &Node::op(n1),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            694,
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
                    c"end->InputAt(0)".as_ptr(),
                    &raw const n1,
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            695,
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
                    c"end->InputAt(1)".as_ptr(),
                    &raw const n1,
                    &Node::input_at(end, 1),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            696,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                    &raw mut gtest_ar,
                    c"&kOpA2".as_ptr(),
                    c"end->op()".as_ptr(),
                    &OP_A2.p(),
                    &Node::op(end),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            697,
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
                    c"n2->UseCount()".as_ptr(),
                    &0,
                    &Node::use_count(n2),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            698,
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
                    c"n3->UseCount()".as_ptr(),
                    &0,
                    &Node::use_count(n3),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            699,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static GRAPH_REDUCER_TEST_FORWARDING2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_forwarding2_test_test_info() {
    *GRAPH_REDUCER_TEST_FORWARDING2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGraphReducerTestForwarding2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Forwarding2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    680,
                );
                t_2.live()
            },
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                680,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                680,
            ),
            UniquePtrGraphReducerTestForwarding2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GraphReducerTestForwarding2Test>>(
                    TestFactoryImplVtable::<GraphReducerTestForwarding2Test>::new_graph_reducer_test_forwarding2_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTestForwarding2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphReducerTest::construct(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_REDUCER_TEST_FORWARDING2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphReducerTest::destroy(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestForwarding2TestVtable {
    pub destroy: unsafe fn(*mut GraphReducerTestForwarding2Test),
    pub delete: unsafe fn(*mut GraphReducerTestForwarding2Test),
    pub set_up: unsafe fn(*mut GraphReducerTestForwarding2Test),
    pub tear_down: unsafe fn(*mut GraphReducerTestForwarding2Test),
    pub test_body: unsafe fn(*mut GraphReducerTestForwarding2Test),
    pub setup: unsafe fn(*mut GraphReducerTestForwarding2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_REDUCER_TEST_FORWARDING2_TEST_VTABLE: rt::Const<(rt::VTable<GraphReducerTestForwarding2TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GraphReducerTestForwarding2TestVtable {
            destroy: GraphReducerTestForwarding2Test::destroy,
            delete: |p0| unsafe {
                GraphReducerTestForwarding2Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: GraphReducerTestForwarding2Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestForwarding3Test {
    pub base: GraphReducerTest,
}

impl GraphReducerTestForwarding3Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Tests reducing a chain of A1(A1(A1(A1(x)))) => x.
        for i in 0..8i32 {
            let n1 = TFGraph::new_node_2(
                GraphReducerTest::graph(this as *mut GraphReducerTest),
                OP_A0.p() as *const Operator,
            );
            let mut end = n1;
            for _ in 0..i {
                end = TFGraph::new_node_operator_node(
                    GraphReducerTest::graph(this as *mut GraphReducerTest),
                    OP_A1.p() as *const Operator,
                    end,
                );
            }
            TFGraph::set_end(GraphReducerTest::graph(this as *mut GraphReducerTest), end);
            let mut r = A1Forwarder::new();
            for _ in 0..3usize {
                let before = TFGraph::node_count(GraphReducerTest::graph(this as *mut GraphReducerTest));
                GraphReducerTest::reduce_graph(this as *mut GraphReducerTest, &raw mut r as *mut Reducer);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<usize, usize>(
                        &raw mut gtest_ar,
                        c"before".as_ptr(),
                        c"graph()->NodeCount()".as_ptr(),
                        &raw const before,
                        &TFGraph::node_count(GraphReducerTest::graph(this as *mut GraphReducerTest)),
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
                                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                719,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                        &raw mut gtest_ar,
                        c"&kOpA0".as_ptr(),
                        c"n1->op()".as_ptr(),
                        &OP_A0.p(),
                        &Node::op(n1),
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
                                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                720,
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
                        c"graph()->end()".as_ptr(),
                        &raw const n1,
                        &TFGraph::end(GraphReducerTest::graph(this as *mut GraphReducerTest)),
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
                                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                721,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
        }
    }
}

pub static GRAPH_REDUCER_TEST_FORWARDING3_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_forwarding3_test_test_info() {
    *GRAPH_REDUCER_TEST_FORWARDING3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGraphReducerTestForwarding3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Forwarding3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    704,
                );
                t_2.live()
            },
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                704,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                704,
            ),
            UniquePtrGraphReducerTestForwarding3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GraphReducerTestForwarding3Test>>(
                    TestFactoryImplVtable::<GraphReducerTestForwarding3Test>::new_graph_reducer_test_forwarding3_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTestForwarding3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphReducerTest::construct(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_REDUCER_TEST_FORWARDING3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphReducerTest::destroy(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestForwarding3TestVtable {
    pub destroy: unsafe fn(*mut GraphReducerTestForwarding3Test),
    pub delete: unsafe fn(*mut GraphReducerTestForwarding3Test),
    pub set_up: unsafe fn(*mut GraphReducerTestForwarding3Test),
    pub tear_down: unsafe fn(*mut GraphReducerTestForwarding3Test),
    pub test_body: unsafe fn(*mut GraphReducerTestForwarding3Test),
    pub setup: unsafe fn(*mut GraphReducerTestForwarding3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_REDUCER_TEST_FORWARDING3_TEST_VTABLE: rt::Const<(rt::VTable<GraphReducerTestForwarding3TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GraphReducerTestForwarding3TestVtable {
            destroy: GraphReducerTestForwarding3Test::destroy,
            delete: |p0| unsafe {
                GraphReducerTestForwarding3Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: GraphReducerTestForwarding3Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestReduceForward1Test {
    pub base: GraphReducerTest,
}

impl GraphReducerTestReduceForward1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let n1 =
            TFGraph::new_node_2(GraphReducerTest::graph(this as *mut GraphReducerTest), OP_A0.p() as *const Operator);
        let n2 = TFGraph::new_node_operator_node(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            OP_A1.p() as *const Operator,
            n1,
        );
        let n3 = TFGraph::new_node_operator_node(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            OP_A1.p() as *const Operator,
            n1,
        );
        let end = TFGraph::new_node_node_operator_node(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            OP_A2.p() as *const Operator,
            n2,
            n3,
        );
        TFGraph::set_end(GraphReducerTest::graph(this as *mut GraphReducerTest), end);
        let mut r = InPlaceABReducer::new();
        let mut f = B1Forwarder::new();
        // Tests first reducing A => B, then B1(x) => x.
        for _ in 0..3usize {
            let before = TFGraph::node_count(GraphReducerTest::graph(this as *mut GraphReducerTest));
            GraphReducerTest::reduce_graph_with_r2(
                this as *mut GraphReducerTest,
                &raw mut r as *mut Reducer,
                &raw mut f as *mut Reducer,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"before".as_ptr(),
                    c"graph()->NodeCount()".as_ptr(),
                    &raw const before,
                    &TFGraph::node_count(GraphReducerTest::graph(this as *mut GraphReducerTest)),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            741,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                    &raw mut gtest_ar,
                    c"&kOpB0".as_ptr(),
                    c"n1->op()".as_ptr(),
                    &OP_B0.p(),
                    &Node::op(n1),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            742,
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
                        assertion_result: AssertionResult::from_bool(Node::is_dead(n2)),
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
                                __data: c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                __size: 55,
                                _of: std::marker::PhantomData,
                            },
                            743,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"n2->IsDead()".as_ptr(),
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
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"n1".as_ptr(),
                    c"end->InputAt(0)".as_ptr(),
                    &raw const n1,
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            744,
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
                        assertion_result: AssertionResult::from_bool(Node::is_dead(n3)),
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
                                __data: c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                __size: 55,
                                _of: std::marker::PhantomData,
                            },
                            745,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"n3->IsDead()".as_ptr(),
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
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"n1".as_ptr(),
                    c"end->InputAt(0)".as_ptr(),
                    &raw const n1,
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            746,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                    &raw mut gtest_ar,
                    c"&kOpB2".as_ptr(),
                    c"end->op()".as_ptr(),
                    &OP_B2.p(),
                    &Node::op(end),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            747,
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
                    c"n2->UseCount()".as_ptr(),
                    &0,
                    &Node::use_count(n2),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            748,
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
                    c"n3->UseCount()".as_ptr(),
                    &0,
                    &Node::use_count(n3),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            749,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static GRAPH_REDUCER_TEST_REDUCE_FORWARD1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_reduce_forward1_test_test_info() {
    *GRAPH_REDUCER_TEST_REDUCE_FORWARD1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGraphReducerTestReduceForward1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReduceForward1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    727,
                );
                t_2.live()
            },
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                727,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                727,
            ),
            UniquePtrGraphReducerTestReduceForward1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GraphReducerTestReduceForward1Test>>(TestFactoryImplVtable::<GraphReducerTestReduceForward1Test>::new_graph_reducer_test_reduce_forward1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTestReduceForward1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphReducerTest::construct(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_REDUCER_TEST_REDUCE_FORWARD1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphReducerTest::destroy(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestReduceForward1TestVtable {
    pub destroy: unsafe fn(*mut GraphReducerTestReduceForward1Test),
    pub delete: unsafe fn(*mut GraphReducerTestReduceForward1Test),
    pub set_up: unsafe fn(*mut GraphReducerTestReduceForward1Test),
    pub tear_down: unsafe fn(*mut GraphReducerTestReduceForward1Test),
    pub test_body: unsafe fn(*mut GraphReducerTestReduceForward1Test),
    pub setup: unsafe fn(*mut GraphReducerTestReduceForward1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_REDUCER_TEST_REDUCE_FORWARD1_TEST_VTABLE: rt::Const<(
    rt::VTable<GraphReducerTestReduceForward1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphReducerTestReduceForward1TestVtable {
        destroy: GraphReducerTestReduceForward1Test::destroy,
        delete: |p0| unsafe {
            GraphReducerTestReduceForward1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GraphReducerTestReduceForward1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestSorter1Test {
    pub base: GraphReducerTest,
}

impl GraphReducerTestSorter1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut r = AB2Sorter::new();
        for i in 0..6i32 {
            let n1 = TFGraph::new_node_2(
                GraphReducerTest::graph(this as *mut GraphReducerTest),
                OP_A0.p() as *const Operator,
            );
            let n2 = TFGraph::new_node_operator_node(
                GraphReducerTest::graph(this as *mut GraphReducerTest),
                OP_A1.p() as *const Operator,
                n1,
            );
            let n3 = TFGraph::new_node_operator_node(
                GraphReducerTest::graph(this as *mut GraphReducerTest),
                OP_A1.p() as *const Operator,
                n1,
            );
            let mut end: *mut Node = std::ptr::null_mut::<Node>(); // Initialize to please the compiler.
            if i == 0 {
                end = TFGraph::new_node_node_operator_node(
                    GraphReducerTest::graph(this as *mut GraphReducerTest),
                    OP_A2.p() as *const Operator,
                    n2,
                    n3,
                );
            }
            if i == 1 {
                end = TFGraph::new_node_node_operator_node(
                    GraphReducerTest::graph(this as *mut GraphReducerTest),
                    OP_A2.p() as *const Operator,
                    n3,
                    n2,
                );
            }
            if i == 2 {
                end = TFGraph::new_node_node_operator_node(
                    GraphReducerTest::graph(this as *mut GraphReducerTest),
                    OP_A2.p() as *const Operator,
                    n2,
                    n1,
                );
            }
            if i == 3 {
                end = TFGraph::new_node_node_operator_node(
                    GraphReducerTest::graph(this as *mut GraphReducerTest),
                    OP_A2.p() as *const Operator,
                    n1,
                    n2,
                );
            }
            if i == 4 {
                end = TFGraph::new_node_node_operator_node(
                    GraphReducerTest::graph(this as *mut GraphReducerTest),
                    OP_A2.p() as *const Operator,
                    n3,
                    n1,
                );
            }
            if i == 5 {
                end = TFGraph::new_node_node_operator_node(
                    GraphReducerTest::graph(this as *mut GraphReducerTest),
                    OP_A2.p() as *const Operator,
                    n1,
                    n3,
                );
            }
            TFGraph::set_end(GraphReducerTest::graph(this as *mut GraphReducerTest), end);
            let before = TFGraph::node_count(GraphReducerTest::graph(this as *mut GraphReducerTest));
            GraphReducerTest::reduce_graph(this as *mut GraphReducerTest, &raw mut r as *mut Reducer);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"before".as_ptr(),
                    c"graph()->NodeCount()".as_ptr(),
                    &raw const before,
                    &TFGraph::node_count(GraphReducerTest::graph(this as *mut GraphReducerTest)),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            773,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                    &raw mut gtest_ar,
                    c"&kOpA0".as_ptr(),
                    c"n1->op()".as_ptr(),
                    &OP_A0.p(),
                    &Node::op(n1),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            774,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                    &raw mut gtest_ar,
                    c"&kOpA1".as_ptr(),
                    c"n2->op()".as_ptr(),
                    &OP_A1.p(),
                    &Node::op(n2),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            775,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                    &raw mut gtest_ar,
                    c"&kOpA1".as_ptr(),
                    c"n3->op()".as_ptr(),
                    &OP_A1.p(),
                    &Node::op(n3),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            776,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                    &raw mut gtest_ar,
                    c"&kOpA2".as_ptr(),
                    c"end->op()".as_ptr(),
                    &OP_A2.p(),
                    &Node::op(end),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            777,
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
                    c"end".as_ptr(),
                    c"graph()->end()".as_ptr(),
                    &raw const end,
                    &TFGraph::end(GraphReducerTest::graph(this as *mut GraphReducerTest)),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            778,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_u32_u32(
                    &raw mut gtest_ar,
                    c"end->InputAt(0)->id()".as_ptr(),
                    c"end->InputAt(1)->id()".as_ptr(),
                    &Node::id(Node::input_at(end, 0)),
                    &Node::id(Node::input_at(end, 1)),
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
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            779,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static GRAPH_REDUCER_TEST_SORTER1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_sorter1_test_test_info() {
    *GRAPH_REDUCER_TEST_SORTER1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGraphReducerTestSorter1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Sorter1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    754,
                );
                t_2.live()
            },
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                754,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                754,
            ),
            UniquePtrGraphReducerTestSorter1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GraphReducerTestSorter1Test>>(
                    TestFactoryImplVtable::<GraphReducerTestSorter1Test>::new_graph_reducer_test_sorter1_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTestSorter1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphReducerTest::construct(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_REDUCER_TEST_SORTER1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphReducerTest::destroy(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestSorter1TestVtable {
    pub destroy: unsafe fn(*mut GraphReducerTestSorter1Test),
    pub delete: unsafe fn(*mut GraphReducerTestSorter1Test),
    pub set_up: unsafe fn(*mut GraphReducerTestSorter1Test),
    pub tear_down: unsafe fn(*mut GraphReducerTestSorter1Test),
    pub test_body: unsafe fn(*mut GraphReducerTestSorter1Test),
    pub setup: unsafe fn(*mut GraphReducerTestSorter1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_REDUCER_TEST_SORTER1_TEST_VTABLE: rt::Const<(rt::VTable<GraphReducerTestSorter1TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GraphReducerTestSorter1TestVtable {
            destroy: GraphReducerTestSorter1Test::destroy,
            delete: |p0| unsafe {
                GraphReducerTestSorter1Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: GraphReducerTestSorter1Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

/// Generate a node graph with the given permutations.
pub unsafe fn gen_dag(graph: *mut TFGraph, p3: *mut i32, p2: *mut i32, p1: *mut i32) {
    let level4 = TFGraph::new_node_2(graph, OP_A0.p() as *const Operator);
    let mut level3: [*mut Node; 2] = [
        TFGraph::new_node_operator_node(graph, OP_A1.p() as *const Operator, level4),
        TFGraph::new_node_operator_node(graph, OP_A1.p() as *const Operator, level4),
    ];
    let mut level2: [*mut Node; 4] = [
        TFGraph::new_node_operator_node(
            graph,
            OP_A1.p() as *const Operator,
            *(&raw mut level3 as *mut *mut Node).offset(*p3.add(0) as isize),
        ),
        TFGraph::new_node_operator_node(
            graph,
            OP_A1.p() as *const Operator,
            *(&raw mut level3 as *mut *mut Node).offset(*p3.add(1) as isize),
        ),
        TFGraph::new_node_operator_node(
            graph,
            OP_A1.p() as *const Operator,
            *(&raw mut level3 as *mut *mut Node).offset(*p3.add(0) as isize),
        ),
        TFGraph::new_node_operator_node(
            graph,
            OP_A1.p() as *const Operator,
            *(&raw mut level3 as *mut *mut Node).offset(*p3.add(1) as isize),
        ),
    ];
    let mut level1: [*mut Node; 2] = [
        TFGraph::new_node_node_operator_node(
            graph,
            OP_A2.p() as *const Operator,
            *(&raw mut level2 as *mut *mut Node).offset(*p2.add(0) as isize),
            *(&raw mut level2 as *mut *mut Node).offset(*p2.add(1) as isize),
        ),
        TFGraph::new_node_node_operator_node(
            graph,
            OP_A2.p() as *const Operator,
            *(&raw mut level2 as *mut *mut Node).offset(*p2.add(2) as isize),
            *(&raw mut level2 as *mut *mut Node).offset(*p2.add(3) as isize),
        ),
    ];
    let end = TFGraph::new_node_node_operator_node(
        graph,
        OP_A2.p() as *const Operator,
        *(&raw mut level1 as *mut *mut Node).offset(*p1.add(0) as isize),
        *(&raw mut level1 as *mut *mut Node).offset(*p1.add(1) as isize),
    );
    TFGraph::set_end(graph, end);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestSortForwardReduceTest {
    pub base: GraphReducerTest,
}

impl GraphReducerTestSortForwardReduceTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Tests combined reductions on a series of DAGs.
        for j in 0..2i32 {
            let mut p3: [i32; 2] = [j, 1 - j];
            for m in 0..2i32 {
                let mut p1: [i32; 2] = [m, 1 - m];
                for k in 0..24i32 {
                    // All permutations of 0, 1, 2, 3
                    let mut p2: [i32; 4] = [-1, -1, -1, -1];
                    let mut n = k;
                    let mut d: i32 = 4;
                    while d >= 1 {
                        // Construct permutation.
                        let mut p = n % d;
                        for z in 0..4i32 {
                            if *(&raw mut p2 as *mut i32).offset(z as isize) == -1 {
                                if p == 0 {
                                    *(&raw mut p2 as *mut i32).offset(z as isize) = d - 1;
                                }
                                p = p.wrapping_sub(1);
                            }
                        }
                        n = n / d;
                        d -= 1;
                    }
                    gen_dag(
                        GraphReducerTest::graph(this as *mut GraphReducerTest),
                        &raw mut p3 as *mut i32,
                        &raw mut p2 as *mut i32,
                        &raw mut p1 as *mut i32,
                    );
                    let mut r1 = AB2Sorter::new();
                    let mut r2 = A1Forwarder::new();
                    let mut r3 = InPlaceABReducer::new();
                    GraphReducerTest::reduce_graph_with_r2_and_r3(
                        this as *mut GraphReducerTest,
                        &raw mut r1 as *mut Reducer,
                        &raw mut r2 as *mut Reducer,
                        &raw mut r3 as *mut Reducer,
                    );
                    let end = TFGraph::end(GraphReducerTest::graph(this as *mut GraphReducerTest));
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                            &raw mut gtest_ar,
                            c"&kOpB2".as_ptr(),
                            c"end->op()".as_ptr(),
                            &OP_B2.p(),
                            &Node::op(end),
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
                                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                    836,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    let n1 = Node::input_at(end, 0);
                    let n2 = Node::input_at(end, 1);
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        cmp_helper_ne_ptr_ptr::<Node>(
                            &raw mut gtest_ar,
                            c"n1".as_ptr(),
                            c"n2".as_ptr(),
                            &raw const n1,
                            &raw const n2,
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
                                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                    839,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        cmp_helper_lt_u32_u32(
                            &raw mut gtest_ar,
                            c"n1->id()".as_ptr(),
                            c"n2->id()".as_ptr(),
                            &Node::id(n1),
                            &Node::id(n2),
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
                                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                    840,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                            &raw mut gtest_ar,
                            c"&kOpB2".as_ptr(),
                            c"n1->op()".as_ptr(),
                            &OP_B2.p(),
                            &Node::op(n1),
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
                                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                    841,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                            &raw mut gtest_ar,
                            c"&kOpB2".as_ptr(),
                            c"n2->op()".as_ptr(),
                            &OP_B2.p(),
                            &Node::op(n2),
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
                                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                    842,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    let n4 = Node::input_at(n1, 0);
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                            &raw mut gtest_ar,
                            c"&kOpB0".as_ptr(),
                            c"n4->op()".as_ptr(),
                            &OP_B0.p(),
                            &Node::op(n4),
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
                                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                    844,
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
                            c"n4".as_ptr(),
                            c"n1->InputAt(1)".as_ptr(),
                            &raw const n4,
                            &Node::input_at(n1, 1),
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
                                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                    845,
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
                            c"n4".as_ptr(),
                            c"n2->InputAt(0)".as_ptr(),
                            &raw const n4,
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
                                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                    846,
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
                            c"n4".as_ptr(),
                            c"n2->InputAt(1)".as_ptr(),
                            &raw const n4,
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
                                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                    847,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                }
            }
        }
    }
}

pub static GRAPH_REDUCER_TEST_SORT_FORWARD_REDUCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_sort_forward_reduce_test_test_info() {
    *GRAPH_REDUCER_TEST_SORT_FORWARD_REDUCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGraphReducerTestSortForwardReduceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SortForwardReduce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    807,
                );
                t_2.live()
            },
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                807,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                807,
            ),
            UniquePtrGraphReducerTestSortForwardReduceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GraphReducerTestSortForwardReduceTest>>(TestFactoryImplVtable::<GraphReducerTestSortForwardReduceTest>::new_graph_reducer_test_sort_forward_reduce_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTestSortForwardReduceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphReducerTest::construct(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_REDUCER_TEST_SORT_FORWARD_REDUCE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphReducerTest::destroy(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestSortForwardReduceTestVtable {
    pub destroy: unsafe fn(*mut GraphReducerTestSortForwardReduceTest),
    pub delete: unsafe fn(*mut GraphReducerTestSortForwardReduceTest),
    pub set_up: unsafe fn(*mut GraphReducerTestSortForwardReduceTest),
    pub tear_down: unsafe fn(*mut GraphReducerTestSortForwardReduceTest),
    pub test_body: unsafe fn(*mut GraphReducerTestSortForwardReduceTest),
    pub setup: unsafe fn(*mut GraphReducerTestSortForwardReduceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_REDUCER_TEST_SORT_FORWARD_REDUCE_TEST_VTABLE: rt::Const<(
    rt::VTable<GraphReducerTestSortForwardReduceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphReducerTestSortForwardReduceTestVtable {
        destroy: GraphReducerTestSortForwardReduceTest::destroy,
        delete: |p0| unsafe {
            GraphReducerTestSortForwardReduceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GraphReducerTestSortForwardReduceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestOrderTest {
    pub base: GraphReducerTest,
}

impl GraphReducerTestOrderTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that the order of reducers doesn't matter, as they should be
        // rerun for changed nodes.
        for i in 0..2i32 {
            let n1 = TFGraph::new_node_2(
                GraphReducerTest::graph(this as *mut GraphReducerTest),
                OP_A0.p() as *const Operator,
            );
            let end = TFGraph::new_node_operator_node(
                GraphReducerTest::graph(this as *mut GraphReducerTest),
                OP_A1.p() as *const Operator,
                n1,
            );
            TFGraph::set_end(GraphReducerTest::graph(this as *mut GraphReducerTest), end);
            let mut abr = InPlaceABReducer::new();
            let mut bcr = InPlaceBCReducer::new();
            // Tests A* => C* with in-place updates.
            for _ in 0..3usize {
                let before = TFGraph::node_count(GraphReducerTest::graph(this as *mut GraphReducerTest));
                if i == 0 {
                    GraphReducerTest::reduce_graph_with_r2(
                        this as *mut GraphReducerTest,
                        &raw mut abr as *mut Reducer,
                        &raw mut bcr as *mut Reducer,
                    );
                } else {
                    GraphReducerTest::reduce_graph_with_r2(
                        this as *mut GraphReducerTest,
                        &raw mut bcr as *mut Reducer,
                        &raw mut abr as *mut Reducer,
                    );
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<usize, usize>(
                        &raw mut gtest_ar,
                        c"before".as_ptr(),
                        c"graph()->NodeCount()".as_ptr(),
                        &raw const before,
                        &TFGraph::node_count(GraphReducerTest::graph(this as *mut GraphReducerTest)),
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
                                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                874,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                        &raw mut gtest_ar,
                        c"&kOpC0".as_ptr(),
                        c"n1->op()".as_ptr(),
                        &OP_C0.p(),
                        &Node::op(n1),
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
                                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                875,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare_ptr_ptr::<TestOperator, Operator>(
                        &raw mut gtest_ar,
                        c"&kOpC1".as_ptr(),
                        c"end->op()".as_ptr(),
                        &OP_C1.p(),
                        &Node::op(end),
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
                                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                876,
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
                        c"end->InputAt(0)".as_ptr(),
                        &raw const n1,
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
                                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                877,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
        }
    }
}

pub static GRAPH_REDUCER_TEST_ORDER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_order_test_test_info() {
    *GRAPH_REDUCER_TEST_ORDER_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrGraphReducerTestOrderTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Order".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        854,
                    );
                    t_2.live()
                },
                get_type_id_graph_reducer_test(),
                SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                    854,
                ),
                SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                    854,
                ),
                UniquePtrGraphReducerTestOrderTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<GraphReducerTestOrderTest>>(
                        TestFactoryImplVtable::<GraphReducerTestOrderTest>::new_graph_reducer_test_order_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl GraphReducerTestOrderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphReducerTest::construct(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GRAPH_REDUCER_TEST_ORDER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphReducerTest::destroy(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestOrderTestVtable {
    pub destroy: unsafe fn(*mut GraphReducerTestOrderTest),
    pub delete: unsafe fn(*mut GraphReducerTestOrderTest),
    pub set_up: unsafe fn(*mut GraphReducerTestOrderTest),
    pub tear_down: unsafe fn(*mut GraphReducerTestOrderTest),
    pub test_body: unsafe fn(*mut GraphReducerTestOrderTest),
    pub setup: unsafe fn(*mut GraphReducerTestOrderTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_REDUCER_TEST_ORDER_TEST_VTABLE: rt::Const<(rt::VTable<GraphReducerTestOrderTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GraphReducerTestOrderTestVtable {
            destroy: GraphReducerTestOrderTest::destroy,
            delete: |p0| unsafe {
                GraphReducerTestOrderTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: GraphReducerTestOrderTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
