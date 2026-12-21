// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/graph-reducer-unittest.cc, test/unittests/compiler/graph-reducer-unittest.h

use std::ptr;
use crate::lib::functional::{__policy_storage, function, function_2, function_3, function_5, function_7, function_9};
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
use crate::lib::ostream::ostream;
use crate::lib::string::string;
use crate::lib::tuple::{
    TupleMatcher, TupleMatcherMatcher, TupleNodeMatcherNode, TupleNodeMatcherU32, tuple, tuple_0, tuple_1, tuple_2,
    tuple_4,
};
use crate::src::base::flags::Flags;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, GraphReducer, Reducer, Reduction};
use crate::src::compiler::node::{Node, NodeUses};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{Operator, OperatorProperty, PrintVerbosity};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::zone::zone::ZoneObject;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_actions::BuiltInDefaultValuePtr;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    unordered_elements_are_with_2_matchers, unordered_elements_are_with_3_matchers,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_le_u32_u32, cmp_helper_lt_u32_u32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_advanced_reducer_test, get_type_id_graph_reducer_test,
};
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    BuiltInDefaultValue, DefaultValue, OnceAction, ReturnAction, return_,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    elements_are_with_matcher, make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_nice_strict::StrictMock;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    FunctionMocker, MockSpec, MockSpec_3, Sequence,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::WithoutMatchers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_eq_4,
    expect_eq_5, expect_false, expect_false_2, expect_ne, expect_ne_5, expect_true,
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
pub struct MockAdvancedReducerEditor {
    pub base: AdvancedReducerEditor,
    pub gmock01_revisit_16: FunctionMocker,
    pub gmock02_replace_17: FunctionMocker,
    pub gmock03_replace_18: FunctionMocker,
    pub gmock04_replace_with_value_19: FunctionMocker,
}

rt::derives!(MockAdvancedReducerEditor, base: AdvancedReducerEditor);

impl MockAdvancedReducerEditor {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<AdvancedReducerEditor>().m() = AdvancedReducerEditor::new();
        self.m().vptr = Ptr::new(rt::table!(MOCK_ADVANCED_REDUCER_EDITOR_VTABLE));
        self.gmock01_revisit_16.construct_20();
        self.gmock02_replace_17.construct_21();
        self.gmock03_replace_18.construct_22();
        self.gmock04_replace_with_value_19.construct_23();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MOCK_ADVANCED_REDUCER_EDITOR_VTABLE));
        self.gmock04_replace_with_value_19.destroy::<TupleNodeMatcherNode, tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>, function_9<*mut Node, *mut Node, *mut Node, *mut Node>>();
        self.gmock03_replace_18
            .destroy::<TupleNodeMatcherU32, tuple<Ptr<Node>, Ptr<Node>, u32>, function_7<*mut Node, *mut Node, u32>>();
        self.gmock02_replace_17.destroy::<TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>>, tuple_2<Ptr<Node>, Ptr<Node>>, function_5<*const __policy_storage, *mut Node, *mut Node>>();
        self.gmock01_revisit_16.destroy::<TupleMatcher<Matcher<Ptr<Node>>>, tuple_1<Ptr<Node>>, function<*const __policy_storage, *mut Node>>();
        AdvancedReducerEditor::destroy(self);
    }

    #[inline]
    pub unsafe fn revisit(&self, gmock_a0: Ptr<Node>) {
        self.gmock01_revisit_16.set_owner_and_name(self.p().cast(), c"Revisit".p());
        self.gmock01_revisit_16.invoke::<_, _, *mut Node>(gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_revisit(
        &self,
        ret: Ptr<MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>>,
        gmock_a0: Ptr<Matcher<Ptr<Node>>>,
    ) {
        self.gmock01_revisit_16.register_owner(self.p().cast());
        self.gmock01_revisit_16.with(ret, Ptr::to(&mut rt::scoped(<Matcher<Ptr<Node>>>::new_copy(gmock_a0)).0));
    }

    #[inline]
    pub unsafe fn replace(&self, gmock_a0: Ptr<Node>, gmock_a1: Ptr<Node>) {
        self.gmock02_replace_17.set_owner_and_name(self.p().cast(), c"Replace".p());
        self.gmock02_replace_17.invoke_fn_node(gmock_a0, gmock_a1);
    }

    #[inline]
    pub unsafe fn gmock_replace(
        &self,
        ret: Ptr<MockSpec_3>,
        gmock_a0: Ptr<Matcher<Ptr<Node>>>,
        gmock_a1: Ptr<Matcher<Ptr<Node>>>,
    ) {
        self.gmock02_replace_17.register_owner(self.p().cast());
        self.gmock02_replace_17.with_matcher(
            ret,
            Ptr::to(&mut rt::scoped(<Matcher<Ptr<Node>>>::new_copy(gmock_a0)).0),
            Ptr::to(&mut rt::scoped(<Matcher<Ptr<Node>>>::new_copy(gmock_a1)).0),
        );
    }

    #[inline]
    pub unsafe fn replace_with_gmock_a2(&self, gmock_a0: Ptr<Node>, gmock_a1: Ptr<Node>, gmock_a2: u32) {
        self.gmock03_replace_18.set_owner_and_name(self.p().cast(), c"Replace".p());
        self.gmock03_replace_18.invoke_fn_u32(gmock_a0, gmock_a1, gmock_a2);
    }

    #[inline]
    pub unsafe fn replace_with_value(
        &self,
        gmock_a0: Ptr<Node>,
        gmock_a1: Ptr<Node>,
        gmock_a2: Ptr<Node>,
        gmock_a3: Ptr<Node>,
    ) {
        self.gmock04_replace_with_value_19.set_owner_and_name(self.p().cast(), c"ReplaceWithValue".p());
        self.gmock04_replace_with_value_19.invoke_fn_node_2(gmock_a0, gmock_a1, gmock_a2, gmock_a3);
    }

    #[inline]
    pub unsafe fn gmock_replace_with_value(
        &self,
        ret: Ptr<MockSpec<TupleNodeMatcherNode>>,
        gmock_a0: Ptr<Matcher<Ptr<Node>>>,
        gmock_a1: Ptr<Matcher<Ptr<Node>>>,
        gmock_a2: Ptr<Matcher<Ptr<Node>>>,
        gmock_a3: Ptr<Matcher<Ptr<Node>>>,
    ) {
        self.gmock04_replace_with_value_19.register_owner(self.p().cast());
        self.gmock04_replace_with_value_19.with_fn(
            ret,
            Ptr::to(&mut rt::scoped(<Matcher<Ptr<Node>>>::new_copy(gmock_a0)).0),
            Ptr::to(&mut rt::scoped(<Matcher<Ptr<Node>>>::new_copy(gmock_a1)).0),
            Ptr::to(&mut rt::scoped(<Matcher<Ptr<Node>>>::new_copy(gmock_a2)).0),
            Ptr::to(&mut rt::scoped(<Matcher<Ptr<Node>>>::new_copy(gmock_a3)).0),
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
        type_info: ptr::null(),
        slots: MockAdvancedReducerEditorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            replace: |p0, p1, p2| unsafe { (*p0).replace(Ptr::new(p1), Ptr::new(p2)) },
            replace_2: |p0, p1, p2, p3| unsafe { (*p0).replace_with_gmock_a2(Ptr::new(p1), Ptr::new(p2), p3) },
            revisit: |p0, p1| unsafe { (*p0).revisit(Ptr::new(p1)) },
            replace_with_value: |p0, p1, p2, p3, p4| unsafe {
                (*p0).replace_with_value(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4))
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestOperator {
    pub base: Operator,
}

rt::derives!(TestOperator, base: Operator);

impl TestOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        opcode: u16,
        properties: Flags<OperatorProperty, u8>,
        op_name: Ptr<i8>,
        value_in: usize,
        value_out: usize,
    ) {
        Operator::construct(self, opcode, properties, op_name, value_in, 0, 0, value_out, 0, 0);
        self.m().vptr = Ptr::new(rt::table!(TEST_OPERATOR_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestOperatorVtable {
    pub destroy: unsafe fn(*mut TestOperator),
    pub delete: unsafe fn(*mut TestOperator),
    pub equals: unsafe fn(*const TestOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const TestOperator) -> usize,
    pub print_to_impl: unsafe fn(*const TestOperator, *mut ostream, i32),
}

pub static TEST_OPERATOR_VTABLE: rt::Const<(rt::VTable<TestOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestOperatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<TestOperator>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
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
    OP_A0.p().construct(
        OPCODE_A0 as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
        c"opa1".p(),
        0,
        1,
    );
}

pub static OP_A1: rt::Global<TestOperator> = rt::Global::zeroed();

pub unsafe fn start_op_a1() {
    OP_A1.p().construct(
        OPCODE_A1 as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"opa2".p(),
        1,
        1,
    );
}

pub static OP_A2: rt::Global<TestOperator> = rt::Global::zeroed();

pub unsafe fn start_op_a2() {
    OP_A2.p().construct(
        OPCODE_A2 as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"opa3".p(),
        2,
        1,
    );
}

pub static OP_B0: rt::Global<TestOperator> = rt::Global::zeroed();

pub unsafe fn start_op_b0() {
    OP_B0.p().construct(
        OPCODE_B0 as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
        c"opb0".p(),
        0,
        1,
    );
}

pub static OP_B1: rt::Global<TestOperator> = rt::Global::zeroed();

pub unsafe fn start_op_b1() {
    OP_B1.p().construct(
        OPCODE_B1 as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
        c"opb1".p(),
        1,
        1,
    );
}

pub static OP_B2: rt::Global<TestOperator> = rt::Global::zeroed();

pub unsafe fn start_op_b2() {
    OP_B2.p().construct(
        OPCODE_B2 as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
        c"opb2".p(),
        2,
        1,
    );
}

pub static OP_C0: rt::Global<TestOperator> = rt::Global::zeroed();

pub unsafe fn start_op_c0() {
    OP_C0.p().construct(
        OPCODE_C0 as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
        c"opc0".p(),
        0,
        1,
    );
}

pub static OP_C1: rt::Global<TestOperator> = rt::Global::zeroed();

pub unsafe fn start_op_c1() {
    OP_C1.p().construct(
        OPCODE_C1 as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
        c"opc1".p(),
        1,
        1,
    );
}

pub static OP_C2: rt::Global<TestOperator> = rt::Global::zeroed();

pub unsafe fn start_op_c2() {
    OP_C2.p().construct(
        OPCODE_C2 as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
        c"opc2".p(),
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

rt::derives!(MockReducer, base: Reducer);

impl MockReducer {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<Reducer>().m() = Reducer::new();
        self.m().vptr = Ptr::new(rt::table!(MOCK_REDUCER_VTABLE));
        self.gmock10_reducer_name_59.construct_3();
        self.gmock01_reduce_60.construct_11();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MOCK_REDUCER_VTABLE));
        self.gmock01_reduce_60
            .destroy::<TupleMatcher<Matcher<Ptr<Node>>>, tuple_1<Ptr<Node>>, function_2<*mut Node, Reduction>>();
        self.gmock10_reducer_name_59.destroy::<tuple_0, tuple_0, function_3<*const i8>>();
        Reducer::destroy(self);
    }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> {
        self.gmock10_reducer_name_59.set_owner_and_name(self.p().cast(), c"reducer_name".p());
        self.gmock10_reducer_name_59.invoke_2::<Ptr<i8>, *const i8, BuiltInDefaultValuePtr>()
    }

    #[inline]
    pub unsafe fn reduce(&self, gmock_a0: Ptr<Node>) -> Reduction {
        self.gmock01_reduce_60.set_owner_and_name(self.p().cast(), c"Reduce".p());
        self.gmock01_reduce_60.invoke_3::<_, Reduction, _, Node, BuiltInDefaultValue<Reduction>>(gmock_a0)
    }

    #[inline]
    pub unsafe fn gmock_reduce(
        &self,
        ret: Ptr<MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>>,
        gmock_a0: Ptr<Matcher<Ptr<Node>>>,
    ) {
        self.gmock01_reduce_60.register_owner(self.p().cast());
        self.gmock01_reduce_60.with(ret, Ptr::to(&mut rt::scoped(<Matcher<Ptr<Node>>>::new_copy(gmock_a0)).0));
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
    type_info: ptr::null(),
    slots: MockReducerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
        finalize: |p0| unsafe { Ptr::new(p0 as *mut Reducer).finalize() },
        reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
    },
},));

/// Replaces all "A" operators with "B" operators without creating new nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InPlaceABReducer {
    pub base: Reducer,
}

rt::derives!(InPlaceABReducer, base: Reducer);

impl InPlaceABReducer {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Reducer::new() };
        this.vptr = Ptr::new(rt::table!(IN_PLACE_AB_REDUCER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { Reducer::destroy(self); }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"InPlaceABReducer".p() }

    #[inline]
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        match node.op().opcode() {
            10 /* kOpcodeA0 */ => {
                expect_eq!(Ptr::to(&mut 0), Ptr::to(&mut node.input_count()), i32, i32, c"0", c"node->InputCount()", c"../../test/unittests/compiler/graph-reducer-unittest.cc", 71);
                NodeProperties::change_op(node, OP_B0.p().cast());
                return Reducer::replace(node);
            }
            11 /* kOpcodeA1 */ => {
                expect_eq!(Ptr::to(&mut 1), Ptr::to(&mut node.input_count()), i32, i32, c"1", c"node->InputCount()", c"../../test/unittests/compiler/graph-reducer-unittest.cc", 75);
                NodeProperties::change_op(node, OP_B1.p().cast());
                return Reducer::replace(node);
            }
            12 /* kOpcodeA2 */ => {
                expect_eq!(Ptr::to(&mut 2), Ptr::to(&mut node.input_count()), i32, i32, c"2", c"node->InputCount()", c"../../test/unittests/compiler/graph-reducer-unittest.cc", 79);
                NodeProperties::change_op(node, OP_B2.p().cast());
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
        type_info: ptr::null(),
        slots: InPlaceABReducerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
            finalize: |p0| unsafe { Ptr::new(p0 as *mut Reducer).finalize() },
            reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
        },
    },));

/// Replaces all "A" operators with "B" operators by allocating new nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewABReducer {
    pub base: Reducer,
    pub graph: Ptr<TFGraph>,
}

rt::derives!(NewABReducer, base: Reducer);

impl NewABReducer {
    #[inline]
    pub unsafe fn destroy(&self) { Reducer::destroy(self); }

    #[inline]
    pub unsafe fn new(graph: Ptr<TFGraph>) -> Self {
        let mut this = Self { base: Reducer::new(), graph };
        this.vptr = Ptr::new(rt::table!(NEW_AB_REDUCER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"NewABReducer".p() }

    #[inline]
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        match node.op().opcode() {
            10 /* kOpcodeA0 */ => {
                expect_eq!(Ptr::to(&mut 0), Ptr::to(&mut node.input_count()), i32, i32, c"0", c"node->InputCount()", c"../../test/unittests/compiler/graph-reducer-unittest.cc", 98);
                return Reducer::replace(self.graph.new_node_2(OP_B0.p().cast()));
            }
            11 /* kOpcodeA1 */ => {
                expect_eq!(Ptr::to(&mut 1), Ptr::to(&mut node.input_count()), i32, i32, c"1", c"node->InputCount()", c"../../test/unittests/compiler/graph-reducer-unittest.cc", 101);
                return Reducer::replace(self.graph.new_node_with_node(OP_B1.p().cast(), node.input_at(0)));
            }
            12 /* kOpcodeA2 */ => {
                expect_eq!(Ptr::to(&mut 2), Ptr::to(&mut node.input_count()), i32, i32, c"2", c"node->InputCount()", c"../../test/unittests/compiler/graph-reducer-unittest.cc", 104);
                return Reducer::replace(self.graph.new_node_with_2_nodes(OP_B2.p().cast(), node.input_at(0), node.input_at(1)));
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
    type_info: ptr::null(),
    slots: NewABReducerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
        finalize: |p0| unsafe { Ptr::new(p0 as *mut Reducer).finalize() },
        reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
    },
},));

/// Wraps all "kOpA0" nodes in "kOpB1" operators by allocating new nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct A0Wrapper {
    pub base: Reducer,
    pub graph: Ptr<TFGraph>,
}

rt::derives!(A0Wrapper, base: Reducer);

impl A0Wrapper {
    #[inline]
    pub unsafe fn destroy(&self) { Reducer::destroy(self); }

    #[inline]
    pub unsafe fn new(graph: Ptr<TFGraph>) -> Self {
        let mut this = Self { base: Reducer::new(), graph };
        this.vptr = Ptr::new(rt::table!(A0_WRAPPER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"A0Wrapper".p() }

    #[inline]
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        match node.op().opcode() {
            10 /* kOpcodeA0 */ => {
                expect_eq!(Ptr::to(&mut 0), Ptr::to(&mut node.input_count()), i32, i32, c"0", c"node->InputCount()", c"../../test/unittests/compiler/graph-reducer-unittest.cc", 126);
                return Reducer::replace(self.graph.new_node_with_node(OP_B1.p().cast(), node));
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
    type_info: ptr::null(),
    slots: A0WrapperVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
        finalize: |p0| unsafe { Ptr::new(p0 as *mut Reducer).finalize() },
        reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
    },
},));

/// Wraps all "kOpB0" nodes in two "kOpC1" operators by allocating new nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct B0Wrapper {
    pub base: Reducer,
    pub graph: Ptr<TFGraph>,
}

rt::derives!(B0Wrapper, base: Reducer);

impl B0Wrapper {
    #[inline]
    pub unsafe fn destroy(&self) { Reducer::destroy(self); }

    #[inline]
    pub unsafe fn new(graph: Ptr<TFGraph>) -> Self {
        let mut this = Self { base: Reducer::new(), graph };
        this.vptr = Ptr::new(rt::table!(B0_WRAPPER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"B0Wrapper".p() }

    #[inline]
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        match node.op().opcode() {
            20 /* kOpcodeB0 */ => {
                expect_eq!(Ptr::to(&mut 0), Ptr::to(&mut node.input_count()), i32, i32, c"0", c"node->InputCount()", c"../../test/unittests/compiler/graph-reducer-unittest.cc", 147);
                return Reducer::replace(self.graph.new_node_with_node(OP_C1.p().cast(), self.graph.new_node_with_node(OP_C1.p().cast(), node)));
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
    type_info: ptr::null(),
    slots: B0WrapperVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
        finalize: |p0| unsafe { Ptr::new(p0 as *mut Reducer).finalize() },
        reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
    },
},));

/// Replaces all "kOpA1" nodes with the first input.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct A1Forwarder {
    pub base: Reducer,
}

rt::derives!(A1Forwarder, base: Reducer);

impl A1Forwarder {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Reducer::new() };
        this.vptr = Ptr::new(rt::table!(A1_FORWARDER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { Reducer::destroy(self); }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"A1Forwarder".p() }

    #[inline]
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        match node.op().opcode() {
            11 /* kOpcodeA1 */ => {
                expect_eq!(Ptr::to(&mut 1), Ptr::to(&mut node.input_count()), i32, i32, c"1", c"node->InputCount()", c"../../test/unittests/compiler/graph-reducer-unittest.cc", 165);
                return Reducer::replace(node.input_at(0));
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
    type_info: ptr::null(),
    slots: A1ForwarderVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
        finalize: |p0| unsafe { Ptr::new(p0 as *mut Reducer).finalize() },
        reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
    },
},));

/// Replaces all "kOpB1" nodes with the first input.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct B1Forwarder {
    pub base: Reducer,
}

rt::derives!(B1Forwarder, base: Reducer);

impl B1Forwarder {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Reducer::new() };
        this.vptr = Ptr::new(rt::table!(B1_FORWARDER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { Reducer::destroy(self); }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"B1Forwarder".p() }

    #[inline]
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        match node.op().opcode() {
            21 /* kOpcodeB1 */ => {
                expect_eq!(Ptr::to(&mut 1), Ptr::to(&mut node.input_count()), i32, i32, c"1", c"node->InputCount()", c"../../test/unittests/compiler/graph-reducer-unittest.cc", 180);
                return Reducer::replace(node.input_at(0));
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
    type_info: ptr::null(),
    slots: B1ForwarderVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
        finalize: |p0| unsafe { Ptr::new(p0 as *mut Reducer).finalize() },
        reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
    },
},));

/// Replaces all "B" operators with "C" operators without creating new nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InPlaceBCReducer {
    pub base: Reducer,
}

rt::derives!(InPlaceBCReducer, base: Reducer);

impl InPlaceBCReducer {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Reducer::new() };
        this.vptr = Ptr::new(rt::table!(IN_PLACE_BC_REDUCER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { Reducer::destroy(self); }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"InPlaceBCReducer".p() }

    #[inline]
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        match node.op().opcode() {
            20 /* kOpcodeB0 */ => {
                expect_eq!(Ptr::to(&mut 0), Ptr::to(&mut node.input_count()), i32, i32, c"0", c"node->InputCount()", c"../../test/unittests/compiler/graph-reducer-unittest.cc", 195);
                NodeProperties::change_op(node, OP_C0.p().cast());
                return Reducer::replace(node);
            }
            21 /* kOpcodeB1 */ => {
                expect_eq!(Ptr::to(&mut 1), Ptr::to(&mut node.input_count()), i32, i32, c"1", c"node->InputCount()", c"../../test/unittests/compiler/graph-reducer-unittest.cc", 199);
                NodeProperties::change_op(node, OP_C1.p().cast());
                return Reducer::replace(node);
            }
            22 /* kOpcodeB2 */ => {
                expect_eq!(Ptr::to(&mut 2), Ptr::to(&mut node.input_count()), i32, i32, c"2", c"node->InputCount()", c"../../test/unittests/compiler/graph-reducer-unittest.cc", 203);
                NodeProperties::change_op(node, OP_C2.p().cast());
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
        type_info: ptr::null(),
        slots: InPlaceBCReducerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
            finalize: |p0| unsafe { Ptr::new(p0 as *mut Reducer).finalize() },
            reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
        },
    },));

/// Swaps the inputs to "kOp2A" and "kOp2B" nodes based on ids.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AB2Sorter {
    pub base: Reducer,
}

rt::derives!(AB2Sorter, base: Reducer);

impl AB2Sorter {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Reducer::new() };
        this.vptr = Ptr::new(rt::table!(AB2_SORTER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { Reducer::destroy(self); }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"AB2Sorter".p() }

    #[inline]
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        match node.op().opcode() {
            12 /* kOpcodeA2 */ | 22 /* kOpcodeB2 */ => {
                expect_eq!(Ptr::to(&mut 2), Ptr::to(&mut node.input_count()), i32, i32, c"2", c"node->InputCount()", c"../../test/unittests/compiler/graph-reducer-unittest.cc", 220);
                let x = node.input_at(0);
                let y = node.input_at(1);
                if x.id() > y.id() {
                    node.replace_input(0, y);
                    node.replace_input(1, x);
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
    type_info: ptr::null(),
    slots: AB2SorterVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
        finalize: |p0| unsafe { Ptr::new(p0 as *mut Reducer).finalize() },
        reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTest {
    pub base: TestWithZone,
    pub graph: TFGraph,
    pub tick_counter: TickCounter,
}

rt::derives!(AdvancedReducerTest, base: TestWithZone);

impl AdvancedReducerTest {
    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ADVANCED_REDUCER_TEST_VTABLE));
        self.graph.construct(self.zone());
        self.m().tick_counter = TickCounter::new();
    }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.graph.p() }

    #[inline]
    pub unsafe fn tick_counter(&self) -> Ptr<TickCounter> { self.tick_counter.p() }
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
        type_info: ptr::null(),
        slots: AdvancedReducerTestVtable {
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
pub struct AdvancedReducerTestReplaceTest {
    pub base: AdvancedReducerTest,
}

rt::derives!(AdvancedReducerTestReplaceTest, base: AdvancedReducerTest);

impl AdvancedReducerTestReplaceTest {
    pub unsafe fn test_body(&self) {
        rt::object!(e = StrictMock::<MockAdvancedReducerEditor>::construct());
        let r = AdvancedReducerTestReplaceTestTestBodyDummyReducer::new(e.cast());
        let node0 = self.graph().new_node_2(OP_A0.p().cast());
        let node1 = self.graph().new_node_with_node(OP_A1.p().cast(), node0);
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(node0);
            let a = t.live();
            rt::temp!(t_2, Matcher<Ptr<Node>>);
            t_2.p().construct_from_value(node0);
            rt::temp!(t_3, MockSpec_3);
            e.gmock_replace(t_3.p(), a, t_2.live());
            t_3.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_2<Ptr<Node>, Ptr<Node>>, function_5<*const __policy_storage, *mut Node, *mut Node>>(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), 263, c"e".p(), c"Replace(node0, node0)".p());
        }
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(node1);
            let a = t.live();
            rt::temp!(t_2, Matcher<Ptr<Node>>);
            t_2.p().construct_from_value(node1);
            rt::temp!(t_3, MockSpec_3);
            e.gmock_replace(t_3.p(), a, t_2.live());
            t_3.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_2<Ptr<Node>, Ptr<Node>>, function_5<*const __policy_storage, *mut Node, *mut Node>>(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), 264, c"e".p(), c"Replace(node1, node1)".p());
        }
        expect_false!(
            r.reduce(node0).changed(),
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            c"r.Reduce(node0).Changed()",
            265
        );
        expect_false_2!(
            r.reduce(node1).changed(),
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            c"r.Reduce(node1).Changed()",
            266
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"AdvancedReducerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Replace".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    250,
                ))
                .0,
            ),
            get_type_id_advanced_reducer_test(),
            SuiteApiResolver::<AdvancedReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                250,
            ),
            SuiteApiResolver::<AdvancedReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                250,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAdvancedReducerTestReplaceTest>(
                    TestFactoryImpl::<AdvancedReducerTestReplaceTest>::new_advanced_reducer_test_replace_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTestReplaceTestTestBodyDummyReducer {
    pub base: AdvancedReducer,
}

rt::derives!(AdvancedReducerTestReplaceTestTestBodyDummyReducer, base: AdvancedReducer);

impl AdvancedReducerTestReplaceTestTestBodyDummyReducer {
    #[inline]
    pub unsafe fn destroy(&self) { AdvancedReducer::destroy(self); }

    #[inline]
    pub unsafe fn new(editor: Ptr<AdvancedReducerEditor>) -> Self {
        let mut this = Self { base: AdvancedReducer::new(editor) };
        this.vptr = Ptr::new(rt::table!(ADVANCED_REDUCER_TEST_REPLACE_TEST_TEST_BODY_DUMMY_REDUCER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"DummyReducer".p() }

    #[inline]
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        self.replace_with_replacement(node, node);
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
    type_info: ptr::null(),
    slots: AdvancedReducerTestReplaceTestTestBodyDummyReducerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
        finalize: |p0| unsafe { Ptr::new(p0 as *mut Reducer).finalize() },
        reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
    },
},));

impl AdvancedReducerTestReplaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AdvancedReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ADVANCED_REDUCER_TEST_REPLACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AdvancedReducerTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: AdvancedReducerTestReplaceTestVtable {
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
pub struct AdvancedReducerTestRevisitTest {
    pub base: AdvancedReducerTest,
}

rt::derives!(AdvancedReducerTestRevisitTest, base: AdvancedReducerTest);

impl AdvancedReducerTestRevisitTest {
    pub unsafe fn test_body(&self) {
        rt::object!(e = StrictMock::<MockAdvancedReducerEditor>::construct());
        let r = AdvancedReducerTestRevisitTestTestBodyDummyReducer::new(e.cast());
        let node0 = self.graph().new_node_2(OP_A0.p().cast());
        let node1 = self.graph().new_node_with_node(OP_A1.p().cast(), node0);
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(node0);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>);
            e.gmock_revisit(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1<Ptr<Node>>, function<*const __policy_storage, *mut Node>>(
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                    283,
                    c"e".p(),
                    c"Revisit(node0)".p(),
                );
        }
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(node1);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>);
            e.gmock_revisit(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1<Ptr<Node>>, function<*const __policy_storage, *mut Node>>(
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                    284,
                    c"e".p(),
                    c"Revisit(node1)".p(),
                );
        }
        expect_false!(
            r.reduce(node0).changed(),
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            c"r.Reduce(node0).Changed()",
            285
        );
        expect_false_2!(
            r.reduce(node1).changed(),
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            c"r.Reduce(node1).Changed()",
            286
        );
    }
}

pub static ADVANCED_REDUCER_TEST_REVISIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_advanced_reducer_test_revisit_test_test_info() {
    *ADVANCED_REDUCER_TEST_REVISIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"AdvancedReducerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Revisit".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    270,
                ))
                .0,
            ),
            get_type_id_advanced_reducer_test(),
            SuiteApiResolver::<AdvancedReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                270,
            ),
            SuiteApiResolver::<AdvancedReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                270,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAdvancedReducerTestRevisitTest>(
                    TestFactoryImpl::<AdvancedReducerTestRevisitTest>::new_advanced_reducer_test_revisit_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTestRevisitTestTestBodyDummyReducer {
    pub base: AdvancedReducer,
}

rt::derives!(AdvancedReducerTestRevisitTestTestBodyDummyReducer, base: AdvancedReducer);

impl AdvancedReducerTestRevisitTestTestBodyDummyReducer {
    #[inline]
    pub unsafe fn destroy(&self) { AdvancedReducer::destroy(self); }

    #[inline]
    pub unsafe fn new(editor: Ptr<AdvancedReducerEditor>) -> Self {
        let mut this = Self { base: AdvancedReducer::new(editor) };
        this.vptr = Ptr::new(rt::table!(ADVANCED_REDUCER_TEST_REVISIT_TEST_TEST_BODY_DUMMY_REDUCER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"DummyReducer".p() }

    #[inline]
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        self.revisit(node);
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
    type_info: ptr::null(),
    slots: AdvancedReducerTestRevisitTestTestBodyDummyReducerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
        finalize: |p0| unsafe { Ptr::new(p0 as *mut Reducer).finalize() },
        reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
    },
},));

impl AdvancedReducerTestRevisitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AdvancedReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ADVANCED_REDUCER_TEST_REVISIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AdvancedReducerTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: AdvancedReducerTestRevisitTestVtable {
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
pub struct ReplaceWithValueReducer {
    pub base: AdvancedReducer,
}

rt::derives!(ReplaceWithValueReducer, base: AdvancedReducer);

impl ReplaceWithValueReducer {
    #[inline]
    pub unsafe fn destroy(&self) { AdvancedReducer::destroy(self); }

    #[inline]
    pub unsafe fn new(editor: Ptr<AdvancedReducerEditor>) -> Self {
        let mut this = Self { base: AdvancedReducer::new(editor) };
        this.vptr = Ptr::new(rt::table!(REPLACE_WITH_VALUE_REDUCER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"ReplaceWithValueReducer".p() }

    #[inline]
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction { Reducer::no_change() }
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
        type_info: ptr::null(),
        slots: ReplaceWithValueReducerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
            finalize: |p0| unsafe { Ptr::new(p0 as *mut Reducer).finalize() },
            reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
        },
    },));

pub static MOCK_OPERATOR: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_mock_operator() {
    MOCK_OPERATOR.start().construct(
        IrOpcodeValue::Dead as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"MockOperator".p(),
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
    MOCK_OP_EFFECT.start().construct(
        IrOpcodeValue::Dead as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"MockOpEffect".p(),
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
    MOCK_OP_CONTROL.start().construct(
        IrOpcodeValue::Dead as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"MockOpControl".p(),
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

rt::derives!(AdvancedReducerTestReplaceWithValueValueUseTest, base: AdvancedReducerTest);

impl AdvancedReducerTestReplaceWithValueValueUseTest {
    pub unsafe fn test_body(&self) {
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let node = self.graph().new_node_2(MOCK_OPERATOR.p());
        let start = self.graph().new_node_2(common.start(1));
        let zero = self.graph().new_node_2(common.int32_constant(0));
        let use_value = self.graph().new_node_with_4_nodes(common.return_(1), zero, node, start, start);
        let replacement = self.graph().new_node_2(MOCK_OPERATOR.p());
        rt::object!(
            graph_reducer =
                GraphReducer::construct(self.zone(), self.graph(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null())
        );
        let r = ReplaceWithValueReducer::new(graph_reducer.cast());
        r.replace_with_value(node, replacement, Ptr::null(), Ptr::null());
        expect_eq_4!(
            replacement.p(),
            Ptr::to(&mut use_value.input_at(1)),
            c"replacement",
            c"use_value->InputAt(1)",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            321
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut node.use_count()),
            i32,
            i32,
            c"0",
            c"node->UseCount()",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            322
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut replacement.use_count()),
            i32,
            i32,
            c"1",
            c"replacement->UseCount()",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            323
        );
        rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1<Ptr<Node>>>(use_value)).call_2::<NodeUses, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>, 0>(c"replacement->uses()".p(), Ptr::to(&mut replacement.uses())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                    324,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_VALUE_USE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_advanced_reducer_test_replace_with_value_value_use_test_test_info() {
    *ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_VALUE_USE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AdvancedReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReplaceWithValue_ValueUse".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 311)).0), get_type_id_advanced_reducer_test(), SuiteApiResolver::<AdvancedReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), 311), SuiteApiResolver::<AdvancedReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), 311), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAdvancedReducerTestReplaceWithValueValueUseTest>(TestFactoryImpl::<AdvancedReducerTestReplaceWithValueValueUseTest>::new_advanced_reducer_test_replace_with_value_value_use_test())).0).release().cast())
    };
}

impl AdvancedReducerTestReplaceWithValueValueUseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AdvancedReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_VALUE_USE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AdvancedReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AdvancedReducerTestReplaceWithValueValueUseTestVtable {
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
pub struct AdvancedReducerTestReplaceWithValueEffectUseTest {
    pub base: AdvancedReducerTest,
}

rt::derives!(AdvancedReducerTestReplaceWithValueEffectUseTest, base: AdvancedReducerTest);

impl AdvancedReducerTestReplaceWithValueEffectUseTest {
    pub unsafe fn test_body(&self) {
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let start = self.graph().new_node_2(common.start(1));
        let node = self.graph().new_node_with_node(MOCK_OP_EFFECT.p(), start);
        let use_control = self.graph().new_node_with_node(common.merge(1), start);
        let use_effect = self.graph().new_node_with_2_nodes(common.effect_phi(1), node, use_control);
        let replacement = self.graph().new_node_2(MOCK_OPERATOR.p());
        rt::object!(
            graph_reducer =
                GraphReducer::construct(self.zone(), self.graph(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null())
        );
        let r = ReplaceWithValueReducer::new(graph_reducer.cast());
        r.replace_with_value(node, replacement, Ptr::null(), Ptr::null());
        expect_eq_4!(
            start.p(),
            Ptr::to(&mut use_effect.input_at(0)),
            c"start",
            c"use_effect->InputAt(0)",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            338
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut node.use_count()),
            i32,
            i32,
            c"0",
            c"node->UseCount()",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            339
        );
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut start.use_count()),
            i32,
            i32,
            c"3",
            c"start->UseCount()",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            340
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut replacement.use_count()),
            i32,
            i32,
            c"0",
            c"replacement->UseCount()",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            341
        );
        rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(unordered_elements_are_with_3_matchers(use_effect, use_control, node)).call_2::<NodeUses, (), (), 3>(c"start->uses()".p(), Ptr::to(&mut start.uses())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                    343,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_EFFECT_USE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_advanced_reducer_test_replace_with_value_effect_use_test_test_info() {
    *ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_EFFECT_USE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AdvancedReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReplaceWithValue_EffectUse".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 328)).0), get_type_id_advanced_reducer_test(), SuiteApiResolver::<AdvancedReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), 328), SuiteApiResolver::<AdvancedReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), 328), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAdvancedReducerTestReplaceWithValueEffectUseTest>(TestFactoryImpl::<AdvancedReducerTestReplaceWithValueEffectUseTest>::new_advanced_reducer_test_replace_with_value_effect_use_test())).0).release().cast())
    };
}

impl AdvancedReducerTestReplaceWithValueEffectUseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AdvancedReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_EFFECT_USE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AdvancedReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AdvancedReducerTestReplaceWithValueEffectUseTestVtable {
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
pub struct AdvancedReducerTestReplaceWithValueControlUse1Test {
    pub base: AdvancedReducerTest,
}

rt::derives!(AdvancedReducerTestReplaceWithValueControlUse1Test, base: AdvancedReducerTest);

impl AdvancedReducerTestReplaceWithValueControlUse1Test {
    pub unsafe fn test_body(&self) {
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let start = self.graph().new_node_2(common.start(1));
        let node = self.graph().new_node_with_node(MOCK_OP_CONTROL.p(), start);
        let success = self.graph().new_node_with_node(common.if_success(), node);
        let use_control = self.graph().new_node_with_node(common.merge(1), success);
        let replacement = self.graph().new_node_2(MOCK_OPERATOR.p());
        rt::object!(
            graph_reducer =
                GraphReducer::construct(self.zone(), self.graph(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null())
        );
        let r = ReplaceWithValueReducer::new(graph_reducer.cast());
        r.replace_with_value(node, replacement, Ptr::null(), Ptr::null());
        expect_eq_4!(
            start.p(),
            Ptr::to(&mut use_control.input_at(0)),
            c"start",
            c"use_control->InputAt(0)",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            357
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut node.use_count()),
            i32,
            i32,
            c"0",
            c"node->UseCount()",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            358
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut start.use_count()),
            i32,
            i32,
            c"2",
            c"start->UseCount()",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            359
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut replacement.use_count()),
            i32,
            i32,
            c"0",
            c"replacement->UseCount()",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            360
        );
        rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(unordered_elements_are_with_2_matchers(use_control, node)).call_2::<NodeUses, (), (), 2>(c"start->uses()".p(), Ptr::to(&mut start.uses())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                    361,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_CONTROL_USE1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_advanced_reducer_test_replace_with_value_control_use1_test_test_info() {
    *ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_CONTROL_USE1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AdvancedReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReplaceWithValue_ControlUse1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 347)).0), get_type_id_advanced_reducer_test(), SuiteApiResolver::<AdvancedReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), 347), SuiteApiResolver::<AdvancedReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), 347), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAdvancedReducerTestReplaceWithValueControlUse1Test>(TestFactoryImpl::<AdvancedReducerTestReplaceWithValueControlUse1Test>::new_advanced_reducer_test_replace_with_value_control_use1_test())).0).release().cast())
    };
}

impl AdvancedReducerTestReplaceWithValueControlUse1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        AdvancedReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_CONTROL_USE1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AdvancedReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AdvancedReducerTestReplaceWithValueControlUse1TestVtable {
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
pub struct AdvancedReducerTestReplaceWithValueControlUse2Test {
    pub base: AdvancedReducerTest,
}

rt::derives!(AdvancedReducerTestReplaceWithValueControlUse2Test, base: AdvancedReducerTest);

impl AdvancedReducerTestReplaceWithValueControlUse2Test {
    pub unsafe fn test_body(&self) {
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let start = self.graph().new_node_2(common.start(1));
        let effect = self.graph().new_node_2(MOCK_OPERATOR.p());
        let dead = self.graph().new_node_2(MOCK_OPERATOR.p());
        let node = self.graph().new_node_with_node(MOCK_OP_CONTROL.p(), start);
        let success = self.graph().new_node_with_node(common.if_success(), node);
        let exception = self.graph().new_node_with_2_nodes(common.if_exception(), effect, node);
        let use_control = self.graph().new_node_with_node(common.merge(1), success);
        let replacement = self.graph().new_node_2(MOCK_OPERATOR.p());
        rt::object!(
            graph_reducer =
                GraphReducer::construct(self.zone(), self.graph(), self.tick_counter(), Ptr::null(), dead, Ptr::null())
        );
        let r = ReplaceWithValueReducer::new(graph_reducer.cast());
        r.replace_with_value(node, replacement, Ptr::null(), Ptr::null());
        expect_eq_4!(
            start.p(),
            Ptr::to(&mut use_control.input_at(0)),
            c"start",
            c"use_control->InputAt(0)",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            378
        );
        expect_eq_4!(
            dead.p(),
            Ptr::to(&mut exception.input_at(1)),
            c"dead",
            c"exception->InputAt(1)",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            379
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut node.use_count()),
            i32,
            i32,
            c"0",
            c"node->UseCount()",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            380
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut start.use_count()),
            i32,
            i32,
            c"2",
            c"start->UseCount()",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            381
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut dead.use_count()),
            i32,
            i32,
            c"1",
            c"dead->UseCount()",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            382
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut replacement.use_count()),
            i32,
            i32,
            c"0",
            c"replacement->UseCount()",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            383
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(unordered_elements_are_with_2_matchers(use_control, node)).call_2::<NodeUses, (), (), 2>(c"start->uses()".p(), Ptr::to(&mut start.uses())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                        384,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1<Ptr<Node>>>(exception)).call_2::<NodeUses, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>, 0>(c"dead->uses()".p(), Ptr::to(&mut dead.uses())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                    385,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_CONTROL_USE2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_advanced_reducer_test_replace_with_value_control_use2_test_test_info() {
    *ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_CONTROL_USE2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AdvancedReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReplaceWithValue_ControlUse2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 365)).0), get_type_id_advanced_reducer_test(), SuiteApiResolver::<AdvancedReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), 365), SuiteApiResolver::<AdvancedReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), 365), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAdvancedReducerTestReplaceWithValueControlUse2Test>(TestFactoryImpl::<AdvancedReducerTestReplaceWithValueControlUse2Test>::new_advanced_reducer_test_replace_with_value_control_use2_test())).0).release().cast())
    };
}

impl AdvancedReducerTestReplaceWithValueControlUse2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        AdvancedReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_CONTROL_USE2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AdvancedReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AdvancedReducerTestReplaceWithValueControlUse2TestVtable {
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
pub struct AdvancedReducerTestReplaceWithValueControlUse3Test {
    pub base: AdvancedReducerTest,
}

rt::derives!(AdvancedReducerTestReplaceWithValueControlUse3Test, base: AdvancedReducerTest);

impl AdvancedReducerTestReplaceWithValueControlUse3Test {
    pub unsafe fn test_body(&self) {
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let start = self.graph().new_node_2(common.start(1));
        let effect = self.graph().new_node_2(MOCK_OPERATOR.p());
        let dead = self.graph().new_node_2(MOCK_OPERATOR.p());
        let node = self.graph().new_node_with_node(MOCK_OP_CONTROL.p(), start);
        let success = self.graph().new_node_with_node(common.if_success(), node);
        let exception = self.graph().new_node_with_2_nodes(common.if_exception(), effect, node);
        let use_control = self.graph().new_node_with_node(common.merge(1), success);
        let replacement = self.graph().new_node_2(MOCK_OPERATOR.p());
        rt::object!(
            graph_reducer =
                GraphReducer::construct(self.zone(), self.graph(), self.tick_counter(), Ptr::null(), dead, Ptr::null())
        );
        let r = ReplaceWithValueReducer::new(graph_reducer.cast());
        r.replace_with_value(node, replacement, Ptr::null(), Ptr::null());
        expect_eq_4!(
            start.p(),
            Ptr::to(&mut use_control.input_at(0)),
            c"start",
            c"use_control->InputAt(0)",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            402
        );
        expect_eq_4!(
            dead.p(),
            Ptr::to(&mut exception.input_at(1)),
            c"dead",
            c"exception->InputAt(1)",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            403
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut node.use_count()),
            i32,
            i32,
            c"0",
            c"node->UseCount()",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            404
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut start.use_count()),
            i32,
            i32,
            c"2",
            c"start->UseCount()",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            405
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut dead.use_count()),
            i32,
            i32,
            c"1",
            c"dead->UseCount()",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            406
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut replacement.use_count()),
            i32,
            i32,
            c"0",
            c"replacement->UseCount()",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            407
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(unordered_elements_are_with_2_matchers(use_control, node)).call_2::<NodeUses, (), (), 2>(c"start->uses()".p(), Ptr::to(&mut start.uses())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                        408,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1<Ptr<Node>>>(exception)).call_2::<NodeUses, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>, 0>(c"dead->uses()".p(), Ptr::to(&mut dead.uses())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                    409,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_CONTROL_USE3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_advanced_reducer_test_replace_with_value_control_use3_test_test_info() {
    *ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_CONTROL_USE3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AdvancedReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReplaceWithValue_ControlUse3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 389)).0), get_type_id_advanced_reducer_test(), SuiteApiResolver::<AdvancedReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), 389), SuiteApiResolver::<AdvancedReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), 389), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAdvancedReducerTestReplaceWithValueControlUse3Test>(TestFactoryImpl::<AdvancedReducerTestReplaceWithValueControlUse3Test>::new_advanced_reducer_test_replace_with_value_control_use3_test())).0).release().cast())
    };
}

impl AdvancedReducerTestReplaceWithValueControlUse3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        AdvancedReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ADVANCED_REDUCER_TEST_REPLACE_WITH_VALUE_CONTROL_USE3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AdvancedReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AdvancedReducerTestReplaceWithValueControlUse3TestVtable {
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
pub struct GraphReducerTest {
    pub base: TestWithZone,
    pub graph: TFGraph,
    pub tick_counter: TickCounter,
}

rt::derives!(GraphReducerTest, base: TestWithZone);

impl GraphReducerTest {
    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GRAPH_REDUCER_TEST_VTABLE));
        self.graph.construct(self.zone());
        self.m().tick_counter = TickCounter::new();
    }

    #[inline]
    pub unsafe fn set_up_test_suite() { DefaultValue::<Reduction>::set(Reducer::no_change()); }

    #[inline]
    pub unsafe fn tear_down_test_suite() { DefaultValue::<Reduction>::clear(); }

    #[inline]
    pub unsafe fn reduce_node(&self, node: Ptr<Node>, r: Ptr<Reducer>) {
        rt::object!(
            reducer = GraphReducer::construct(
                self.zone(),
                self.graph(),
                self.tick_counter(),
                Ptr::null(),
                Ptr::null(),
                Ptr::null()
            )
        );
        reducer.add_reducer(r);
        reducer.reduce_node(node);
    }

    #[inline]
    pub unsafe fn reduce_node_with_r2(&self, node: Ptr<Node>, r1: Ptr<Reducer>, r2: Ptr<Reducer>) {
        rt::object!(
            reducer = GraphReducer::construct(
                self.zone(),
                self.graph(),
                self.tick_counter(),
                Ptr::null(),
                Ptr::null(),
                Ptr::null()
            )
        );
        reducer.add_reducer(r1);
        reducer.add_reducer(r2);
        reducer.reduce_node(node);
    }

    #[inline]
    pub unsafe fn reduce_node_with_r2_and_r3(
        &self,
        node: Ptr<Node>,
        r1: Ptr<Reducer>,
        r2: Ptr<Reducer>,
        r3: Ptr<Reducer>,
    ) {
        rt::object!(
            reducer = GraphReducer::construct(
                self.zone(),
                self.graph(),
                self.tick_counter(),
                Ptr::null(),
                Ptr::null(),
                Ptr::null()
            )
        );
        reducer.add_reducer(r1);
        reducer.add_reducer(r2);
        reducer.add_reducer(r3);
        reducer.reduce_node(node);
    }

    #[inline]
    pub unsafe fn reduce_graph(&self, r1: Ptr<Reducer>) {
        rt::object!(
            reducer = GraphReducer::construct(
                self.zone(),
                self.graph(),
                self.tick_counter(),
                Ptr::null(),
                Ptr::null(),
                Ptr::null()
            )
        );
        reducer.add_reducer(r1);
        reducer.reduce_graph();
    }

    #[inline]
    pub unsafe fn reduce_graph_with_r2(&self, r1: Ptr<Reducer>, r2: Ptr<Reducer>) {
        rt::object!(
            reducer = GraphReducer::construct(
                self.zone(),
                self.graph(),
                self.tick_counter(),
                Ptr::null(),
                Ptr::null(),
                Ptr::null()
            )
        );
        reducer.add_reducer(r1);
        reducer.add_reducer(r2);
        reducer.reduce_graph();
    }

    #[inline]
    pub unsafe fn reduce_graph_with_r2_and_r3(&self, r1: Ptr<Reducer>, r2: Ptr<Reducer>, r3: Ptr<Reducer>) {
        rt::object!(
            reducer = GraphReducer::construct(
                self.zone(),
                self.graph(),
                self.tick_counter(),
                Ptr::null(),
                Ptr::null(),
                Ptr::null()
            )
        );
        reducer.add_reducer(r1);
        reducer.add_reducer(r2);
        reducer.add_reducer(r3);
        reducer.reduce_graph();
    }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.graph.p() }

    #[inline]
    pub unsafe fn tick_counter(&self) -> Ptr<TickCounter> { self.tick_counter.p() }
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
    type_info: ptr::null(),
    slots: GraphReducerTestVtable {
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
pub struct GraphReducerTestNodeIsDeadAfterReplaceTest {
    pub base: GraphReducerTest,
}

rt::derives!(GraphReducerTestNodeIsDeadAfterReplaceTest, base: GraphReducerTest);

impl GraphReducerTestNodeIsDeadAfterReplaceTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = StrictMock::<MockReducer>::construct());
        let node0 = self.graph().new_node_2(OP_A0.p().cast());
        let node1 = self.graph().new_node_with_node(OP_A1.p().cast(), node0);
        let node2 = self.graph().new_node_with_node(OP_A1.p().cast(), node0);
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>);
            let mut t_3 = rt::room!(ReturnAction<Reduction>);
            t.p().construct_from_value(node0);
            r.gmock_reduce(t_2.p(), t.live());
            rt::temp!(t_4, OnceAction<function_2<*mut Node, Reduction>>);
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1<Ptr<Node>>, function_2<*mut Node, Reduction>>(
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                    484,
                    c"r".p(),
                    c"Reduce(node0)".p(),
                )
                .will_once({
                    t_3 = return_(Reducer::no_change());
                    t_3.to_once_action::<Reduction, function_2<*mut Node, Reduction>>(t_4.p());
                    t_4.live()
                });
        }
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>);
            let mut t_3 = rt::room!(ReturnAction<Reduction>);
            t.p().construct_from_value(node1);
            r.gmock_reduce(t_2.p(), t.live());
            rt::temp!(t_4, OnceAction<function_2<*mut Node, Reduction>>);
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1<Ptr<Node>>, function_2<*mut Node, Reduction>>(
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                    485,
                    c"r".p(),
                    c"Reduce(node1)".p(),
                )
                .will_once({
                    t_3 = return_(Reducer::replace(node2));
                    t_3.to_once_action::<Reduction, function_2<*mut Node, Reduction>>(t_4.p());
                    t_4.live()
                });
        }
        self.reduce_node(node1, r.cast());
        expect_false!(
            node0.is_dead(),
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            c"node0->IsDead()",
            487
        );
        expect_true!(
            node1.is_dead(),
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            c"node1->IsDead()",
            488
        );
        expect_false_2!(
            node2.is_dead(),
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            c"node2->IsDead()",
            489
        );
    }
}

pub static GRAPH_REDUCER_TEST_NODE_IS_DEAD_AFTER_REPLACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_node_is_dead_after_replace_test_test_info() {
    *GRAPH_REDUCER_TEST_NODE_IS_DEAD_AFTER_REPLACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GraphReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"NodeIsDeadAfterReplace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 479)).0), get_type_id_graph_reducer_test(), SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), 479), SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), 479), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGraphReducerTestNodeIsDeadAfterReplaceTest>(TestFactoryImpl::<GraphReducerTestNodeIsDeadAfterReplaceTest>::new_graph_reducer_test_node_is_dead_after_replace_test())).0).release().cast())
    };
}

impl GraphReducerTestNodeIsDeadAfterReplaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GRAPH_REDUCER_TEST_NODE_IS_DEAD_AFTER_REPLACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GraphReducerTestNodeIsDeadAfterReplaceTestVtable {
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
pub struct GraphReducerTestReduceOnceForEveryReducerTest {
    pub base: GraphReducerTest,
}

rt::derives!(GraphReducerTestReduceOnceForEveryReducerTest, base: GraphReducerTest);

impl GraphReducerTestReduceOnceForEveryReducerTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r1 = StrictMock::<MockReducer>::construct());
        rt::object!(r2 = StrictMock::<MockReducer>::construct());
        let node0 = self.graph().new_node_2(OP_A0.p().cast());
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(node0);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>);
            r1.gmock_reduce(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1<Ptr<Node>>, function_2<*mut Node, Reduction>>(
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                    496,
                    c"r1".p(),
                    c"Reduce(node0)".p(),
                );
        }
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(node0);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>);
            r2.gmock_reduce(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1<Ptr<Node>>, function_2<*mut Node, Reduction>>(
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                    497,
                    c"r2".p(),
                    c"Reduce(node0)".p(),
                );
        }
        self.reduce_node_with_r2(node0, r1.cast(), r2.cast());
    }
}

pub static GRAPH_REDUCER_TEST_REDUCE_ONCE_FOR_EVERY_REDUCER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_reduce_once_for_every_reducer_test_test_info() {
    *GRAPH_REDUCER_TEST_REDUCE_ONCE_FOR_EVERY_REDUCER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GraphReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReduceOnceForEveryReducer".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 493)).0), get_type_id_graph_reducer_test(), SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), 493), SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), 493), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGraphReducerTestReduceOnceForEveryReducerTest>(TestFactoryImpl::<GraphReducerTestReduceOnceForEveryReducerTest>::new_graph_reducer_test_reduce_once_for_every_reducer_test())).0).release().cast())
    };
}

impl GraphReducerTestReduceOnceForEveryReducerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GRAPH_REDUCER_TEST_REDUCE_ONCE_FOR_EVERY_REDUCER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GraphReducerTestReduceOnceForEveryReducerTestVtable {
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
pub struct GraphReducerTestReduceAgainAfterChangedTest {
    pub base: GraphReducerTest,
}

rt::derives!(GraphReducerTestReduceAgainAfterChangedTest, base: GraphReducerTest);

impl GraphReducerTestReduceAgainAfterChangedTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(Sequence, s1 = Sequence::new());
        rt::scoped!(Sequence, s2 = Sequence::new());
        rt::scoped!(Sequence, s3 = Sequence::new());
        rt::object!(r1 = StrictMock::<MockReducer>::construct());
        rt::object!(r2 = StrictMock::<MockReducer>::construct());
        rt::object!(r3 = StrictMock::<MockReducer>::construct());
        let node0 = self.graph().new_node_2(OP_A0.p().cast());
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(node0);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>);
            r1.gmock_reduce(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1<Ptr<Node>>, function_2<*mut Node, Reduction>>(
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                    506,
                    c"r1".p(),
                    c"Reduce(node0)".p(),
                );
        }
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(node0);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>);
            r2.gmock_reduce(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1<Ptr<Node>>, function_2<*mut Node, Reduction>>(
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                    507,
                    c"r2".p(),
                    c"Reduce(node0)".p(),
                );
        }
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>);
            let mut t_3 = rt::room!(ReturnAction<Reduction>);
            t.p().construct_from_value(node0);
            r3.gmock_reduce(t_2.p(), t.live());
            rt::temp!(t_4, OnceAction<function_2<*mut Node, Reduction>>);
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1<Ptr<Node>>, function_2<*mut Node, Reduction>>(
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                    508,
                    c"r3".p(),
                    c"Reduce(node0)".p(),
                )
                .in_sequence_with_s2_and_s3(s1.p(), s2.p(), s3.p())
                .will_once({
                    t_3 = return_(Reducer::changed(node0));
                    t_3.to_once_action::<Reduction, function_2<*mut Node, Reduction>>(t_4.p());
                    t_4.live()
                });
        }
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(node0);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>);
            r1.gmock_reduce(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1<Ptr<Node>>, function_2<*mut Node, Reduction>>(
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                    510,
                    c"r1".p(),
                    c"Reduce(node0)".p(),
                )
                .in_sequence(s1.p());
        }
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(node0);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>);
            r2.gmock_reduce(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1<Ptr<Node>>, function_2<*mut Node, Reduction>>(
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                    511,
                    c"r2".p(),
                    c"Reduce(node0)".p(),
                )
                .in_sequence(s2.p());
        }
        self.reduce_node_with_r2_and_r3(node0, r1.cast(), r2.cast(), r3.cast());
    }
}

pub static GRAPH_REDUCER_TEST_REDUCE_AGAIN_AFTER_CHANGED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_reduce_again_after_changed_test_test_info() {
    *GRAPH_REDUCER_TEST_REDUCE_AGAIN_AFTER_CHANGED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GraphReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReduceAgainAfterChanged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 502)).0), get_type_id_graph_reducer_test(), SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), 502), SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), 502), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGraphReducerTestReduceAgainAfterChangedTest>(TestFactoryImpl::<GraphReducerTestReduceAgainAfterChangedTest>::new_graph_reducer_test_reduce_again_after_changed_test())).0).release().cast())
    };
}

impl GraphReducerTestReduceAgainAfterChangedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GRAPH_REDUCER_TEST_REDUCE_AGAIN_AFTER_CHANGED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GraphReducerTestReduceAgainAfterChangedTestVtable {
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
pub struct GraphReducerTestReduceGraphFromEnd1Test {
    pub base: GraphReducerTest,
}

rt::derives!(GraphReducerTestReduceGraphFromEnd1Test, base: GraphReducerTest);

impl GraphReducerTestReduceGraphFromEnd1Test {
    pub unsafe fn test_body(&self) {
        rt::object!(r1 = StrictMock::<MockReducer>::construct());
        let n = self.graph().new_node_2(OP_A0.p().cast());
        let end = self.graph().new_node_with_node(OP_A1.p().cast(), n);
        self.graph().set_end(end);
        let _s = rt::scoped(Sequence::new());
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(n);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>);
            r1.gmock_reduce(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1<Ptr<Node>>, function_2<*mut Node, Reduction>>(
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                    522,
                    c"r1".p(),
                    c"Reduce(n)".p(),
                );
        }
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(end);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>);
            r1.gmock_reduce(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1<Ptr<Node>>, function_2<*mut Node, Reduction>>(
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                    523,
                    c"r1".p(),
                    c"Reduce(end)".p(),
                );
        }
        self.reduce_graph(r1.cast());
    }
}

pub static GRAPH_REDUCER_TEST_REDUCE_GRAPH_FROM_END1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_reduce_graph_from_end1_test_test_info() {
    *GRAPH_REDUCER_TEST_REDUCE_GRAPH_FROM_END1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GraphReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReduceGraphFromEnd1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 516)).0), get_type_id_graph_reducer_test(), SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), 516), SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), 516), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGraphReducerTestReduceGraphFromEnd1Test>(TestFactoryImpl::<GraphReducerTestReduceGraphFromEnd1Test>::new_graph_reducer_test_reduce_graph_from_end1_test())).0).release().cast())
    };
}

impl GraphReducerTestReduceGraphFromEnd1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GRAPH_REDUCER_TEST_REDUCE_GRAPH_FROM_END1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GraphReducerTestReduceGraphFromEnd1TestVtable {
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
pub struct GraphReducerTestReduceGraphFromEnd2Test {
    pub base: GraphReducerTest,
}

rt::derives!(GraphReducerTestReduceGraphFromEnd2Test, base: GraphReducerTest);

impl GraphReducerTestReduceGraphFromEnd2Test {
    pub unsafe fn test_body(&self) {
        rt::object!(r1 = StrictMock::<MockReducer>::construct());
        let n1 = self.graph().new_node_2(OP_A0.p().cast());
        let n2 = self.graph().new_node_with_node(OP_A1.p().cast(), n1);
        let n3 = self.graph().new_node_with_node(OP_A1.p().cast(), n1);
        let end = self.graph().new_node_with_2_nodes(OP_A2.p().cast(), n2, n3);
        self.graph().set_end(end);
        rt::scoped!(Sequence, s1 = Sequence::new());
        rt::scoped!(Sequence, s2 = Sequence::new());
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(n1);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>);
            r1.gmock_reduce(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1<Ptr<Node>>, function_2<*mut Node, Reduction>>(
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                    536,
                    c"r1".p(),
                    c"Reduce(n1)".p(),
                )
                .in_sequence_with_s2(s1.p(), s2.p());
        }
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(n2);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>);
            r1.gmock_reduce(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1<Ptr<Node>>, function_2<*mut Node, Reduction>>(
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                    537,
                    c"r1".p(),
                    c"Reduce(n2)".p(),
                )
                .in_sequence(s1.p());
        }
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(n3);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>);
            r1.gmock_reduce(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1<Ptr<Node>>, function_2<*mut Node, Reduction>>(
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                    538,
                    c"r1".p(),
                    c"Reduce(n3)".p(),
                )
                .in_sequence(s2.p());
        }
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(end);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>);
            r1.gmock_reduce(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1<Ptr<Node>>, function_2<*mut Node, Reduction>>(
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                    539,
                    c"r1".p(),
                    c"Reduce(end)".p(),
                )
                .in_sequence_with_s2(s1.p(), s2.p());
        }
        self.reduce_graph(r1.cast());
    }
}

pub static GRAPH_REDUCER_TEST_REDUCE_GRAPH_FROM_END2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_reduce_graph_from_end2_test_test_info() {
    *GRAPH_REDUCER_TEST_REDUCE_GRAPH_FROM_END2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GraphReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReduceGraphFromEnd2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 528)).0), get_type_id_graph_reducer_test(), SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), 528), SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), 528), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGraphReducerTestReduceGraphFromEnd2Test>(TestFactoryImpl::<GraphReducerTestReduceGraphFromEnd2Test>::new_graph_reducer_test_reduce_graph_from_end2_test())).0).release().cast())
    };
}

impl GraphReducerTestReduceGraphFromEnd2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GRAPH_REDUCER_TEST_REDUCE_GRAPH_FROM_END2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GraphReducerTestReduceGraphFromEnd2TestVtable {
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
pub struct GraphReducerTestReduceInPlace1Test {
    pub base: GraphReducerTest,
}

rt::derives!(GraphReducerTestReduceInPlace1Test, base: GraphReducerTest);

impl GraphReducerTestReduceInPlace1Test {
    pub unsafe fn test_body(&self) {
        let n1 = self.graph().new_node_2(OP_A0.p().cast());
        let end = self.graph().new_node_with_node(OP_A1.p().cast(), n1);
        self.graph().set_end(end);
        // Tests A* => B* with in-place updates.
        let mut r = InPlaceABReducer::new();
        for _ in 0..3i32 {
            let before = self.graph().node_count();
            self.reduce_graph(r.p().cast());
            expect_eq!(
                before.p(),
                Ptr::to(&mut self.graph().node_count()),
                usize,
                usize,
                c"before",
                c"graph()->NodeCount()",
                c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                554
            );
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpB0".p(), c"n1->op()".p(), Ptr::to(&mut OP_B0.p()), Ptr::to(&mut n1.op())));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            555,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpB1".p(), c"end->op()".p(), Ptr::to(&mut OP_B1.p()), Ptr::to(&mut end.op())));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            556,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq_5!(
                n1.p(),
                Ptr::to(&mut end.input_at(0)),
                c"n1",
                c"end->InputAt(0)",
                c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                557
            );
        }
    }
}

pub static GRAPH_REDUCER_TEST_REDUCE_IN_PLACE1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_reduce_in_place1_test_test_info() {
    *GRAPH_REDUCER_TEST_REDUCE_IN_PLACE1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GraphReducerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ReduceInPlace1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    544,
                ))
                .0,
            ),
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                544,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                544,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGraphReducerTestReduceInPlace1Test>(
                    TestFactoryImpl::<GraphReducerTestReduceInPlace1Test>::new_graph_reducer_test_reduce_in_place1_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GraphReducerTestReduceInPlace1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GRAPH_REDUCER_TEST_REDUCE_IN_PLACE1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GraphReducerTestReduceInPlace1TestVtable {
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
pub struct GraphReducerTestReduceInPlace2Test {
    pub base: GraphReducerTest,
}

rt::derives!(GraphReducerTestReduceInPlace2Test, base: GraphReducerTest);

impl GraphReducerTestReduceInPlace2Test {
    pub unsafe fn test_body(&self) {
        let n1 = self.graph().new_node_2(OP_A0.p().cast());
        let n2 = self.graph().new_node_with_node(OP_A1.p().cast(), n1);
        let n3 = self.graph().new_node_with_node(OP_A1.p().cast(), n1);
        let end = self.graph().new_node_with_2_nodes(OP_A2.p().cast(), n2, n3);
        self.graph().set_end(end);
        // Tests A* => B* with in-place updates.
        let mut r = InPlaceABReducer::new();
        for _ in 0..3i32 {
            let before = self.graph().node_count();
            self.reduce_graph(r.p().cast());
            expect_eq!(
                before.p(),
                Ptr::to(&mut self.graph().node_count()),
                usize,
                usize,
                c"before",
                c"graph()->NodeCount()",
                c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                574
            );
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpB0".p(), c"n1->op()".p(), Ptr::to(&mut OP_B0.p()), Ptr::to(&mut n1.op())));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            575,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpB1".p(), c"n2->op()".p(), Ptr::to(&mut OP_B1.p()), Ptr::to(&mut n2.op())));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            576,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq_4!(
                n1.p(),
                Ptr::to(&mut n2.input_at(0)),
                c"n1",
                c"n2->InputAt(0)",
                c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                577
            );
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpB1".p(), c"n3->op()".p(), Ptr::to(&mut OP_B1.p()), Ptr::to(&mut n3.op())));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            578,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq_4!(
                n1.p(),
                Ptr::to(&mut n3.input_at(0)),
                c"n1",
                c"n3->InputAt(0)",
                c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                579
            );
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpB2".p(), c"end->op()".p(), Ptr::to(&mut OP_B2.p()), Ptr::to(&mut end.op())));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            580,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq_4!(
                n2.p(),
                Ptr::to(&mut end.input_at(0)),
                c"n2",
                c"end->InputAt(0)",
                c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                581
            );
            expect_eq_5!(
                n3.p(),
                Ptr::to(&mut end.input_at(1)),
                c"n3",
                c"end->InputAt(1)",
                c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                582
            );
        }
    }
}

pub static GRAPH_REDUCER_TEST_REDUCE_IN_PLACE2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_reduce_in_place2_test_test_info() {
    *GRAPH_REDUCER_TEST_REDUCE_IN_PLACE2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GraphReducerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ReduceInPlace2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    562,
                ))
                .0,
            ),
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                562,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                562,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGraphReducerTestReduceInPlace2Test>(
                    TestFactoryImpl::<GraphReducerTestReduceInPlace2Test>::new_graph_reducer_test_reduce_in_place2_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GraphReducerTestReduceInPlace2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GRAPH_REDUCER_TEST_REDUCE_IN_PLACE2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GraphReducerTestReduceInPlace2TestVtable {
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
pub struct GraphReducerTestReduceNew1Test {
    pub base: GraphReducerTest,
}

rt::derives!(GraphReducerTestReduceNew1Test, base: GraphReducerTest);

impl GraphReducerTestReduceNew1Test {
    pub unsafe fn test_body(&self) {
        let n1 = self.graph().new_node_2(OP_A0.p().cast());
        let n2 = self.graph().new_node_with_node(OP_A1.p().cast(), n1);
        let n3 = self.graph().new_node_with_node(OP_A1.p().cast(), n1);
        let end = self.graph().new_node_with_2_nodes(OP_A2.p().cast(), n2, n3);
        self.graph().set_end(end);
        let mut r = NewABReducer::new(self.graph());
        // Tests A* => B* while creating new nodes.
        for i in 0..3i32 {
            let before = self.graph().node_count();
            self.reduce_graph(r.p().cast());
            if i == 0 {
                expect_ne_5!(
                    before.p(),
                    Ptr::to(&mut self.graph().node_count()),
                    c"before",
                    c"graph()->NodeCount()",
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                    600
                );
            } else {
                expect_eq_2!(
                    before.p(),
                    Ptr::to(&mut self.graph().node_count()),
                    usize,
                    usize,
                    c"before",
                    c"graph()->NodeCount()",
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                    602
                );
            }
            let nend = self.graph().end();
            expect_ne!(
                end.p(),
                nend.p(),
                Node,
                c"end",
                c"nend",
                c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                605
            );
            let nn2 = nend.input_at(0);
            let nn3 = nend.input_at(1);
            let nn1 = nn2.input_at(0);
            expect_eq_4!(
                nn1.p(),
                Ptr::to(&mut nn3.input_at(0)),
                c"nn1",
                c"nn3->InputAt(0)",
                c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                611
            );
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpB0".p(), c"nn1->op()".p(), Ptr::to(&mut OP_B0.p()), Ptr::to(&mut nn1.op())));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            613,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpB1".p(), c"nn2->op()".p(), Ptr::to(&mut OP_B1.p()), Ptr::to(&mut nn2.op())));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            614,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpB1".p(), c"nn3->op()".p(), Ptr::to(&mut OP_B1.p()), Ptr::to(&mut nn3.op())));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            615,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpB2".p(), c"nend->op()".p(), Ptr::to(&mut OP_B2.p()), Ptr::to(&mut nend.op())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                        616,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
    }
}

pub static GRAPH_REDUCER_TEST_REDUCE_NEW1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_reduce_new1_test_test_info() {
    *GRAPH_REDUCER_TEST_REDUCE_NEW1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GraphReducerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ReduceNew1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    587,
                ))
                .0,
            ),
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                587,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                587,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGraphReducerTestReduceNew1Test>(
                    TestFactoryImpl::<GraphReducerTestReduceNew1Test>::new_graph_reducer_test_reduce_new1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GraphReducerTestReduceNew1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GRAPH_REDUCER_TEST_REDUCE_NEW1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphReducerTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: GraphReducerTestReduceNew1TestVtable {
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
pub struct GraphReducerTestWrapping1Test {
    pub base: GraphReducerTest,
}

rt::derives!(GraphReducerTestWrapping1Test, base: GraphReducerTest);

impl GraphReducerTestWrapping1Test {
    pub unsafe fn test_body(&self) {
        let end = self.graph().new_node_2(OP_A0.p().cast());
        self.graph().set_end(end);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut self.graph().node_count()),
            u32,
            usize,
            c"1U",
            c"graph()->NodeCount()",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            624
        );
        let mut r = A0Wrapper::new(self.graph());
        self.reduce_graph(r.p().cast());
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut self.graph().node_count()),
            u32,
            usize,
            c"2U",
            c"graph()->NodeCount()",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            629
        );
        let nend = self.graph().end();
        expect_ne!(
            end.p(),
            nend.p(),
            Node,
            c"end",
            c"nend",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            632
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpB1".p(), c"nend->op()".p(), Ptr::to(&mut OP_B1.p()), Ptr::to(&mut nend.op())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                        633,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut nend.input_count()),
            i32,
            i32,
            c"1",
            c"nend->InputCount()",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            634
        );
        expect_eq_5!(
            end.p(),
            Ptr::to(&mut nend.input_at(0)),
            c"end",
            c"nend->InputAt(0)",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            635
        );
    }
}

pub static GRAPH_REDUCER_TEST_WRAPPING1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_wrapping1_test_test_info() {
    *GRAPH_REDUCER_TEST_WRAPPING1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GraphReducerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Wrapping1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    621,
                ))
                .0,
            ),
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                621,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                621,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGraphReducerTestWrapping1Test>(
                    TestFactoryImpl::<GraphReducerTestWrapping1Test>::new_graph_reducer_test_wrapping1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GraphReducerTestWrapping1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GRAPH_REDUCER_TEST_WRAPPING1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphReducerTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: GraphReducerTestWrapping1TestVtable {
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
pub struct GraphReducerTestWrapping2Test {
    pub base: GraphReducerTest,
}

rt::derives!(GraphReducerTestWrapping2Test, base: GraphReducerTest);

impl GraphReducerTestWrapping2Test {
    pub unsafe fn test_body(&self) {
        let end = self.graph().new_node_2(OP_B0.p().cast());
        self.graph().set_end(end);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut self.graph().node_count()),
            u32,
            usize,
            c"1U",
            c"graph()->NodeCount()",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            642
        );
        let mut r = B0Wrapper::new(self.graph());
        self.reduce_graph(r.p().cast());
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut self.graph().node_count()),
            u32,
            usize,
            c"3U",
            c"graph()->NodeCount()",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            647
        );
        let nend = self.graph().end();
        expect_ne!(
            end.p(),
            nend.p(),
            Node,
            c"end",
            c"nend",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            650
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpC1".p(), c"nend->op()".p(), Ptr::to(&mut OP_C1.p()), Ptr::to(&mut nend.op())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                        651,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut nend.input_count()),
            i32,
            i32,
            c"1",
            c"nend->InputCount()",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            652
        );
        let n1 = nend.input_at(0);
        expect_ne!(
            end.p(),
            n1.p(),
            Node,
            c"end",
            c"n1",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            655
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpC1".p(), c"n1->op()".p(), Ptr::to(&mut OP_C1.p()), Ptr::to(&mut n1.op())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                        656,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut n1.input_count()),
            i32,
            i32,
            c"1",
            c"n1->InputCount()",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            657
        );
        expect_eq_5!(
            end.p(),
            Ptr::to(&mut n1.input_at(0)),
            c"end",
            c"n1->InputAt(0)",
            c"../../test/unittests/compiler/graph-reducer-unittest.cc",
            658
        );
    }
}

pub static GRAPH_REDUCER_TEST_WRAPPING2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_wrapping2_test_test_info() {
    *GRAPH_REDUCER_TEST_WRAPPING2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GraphReducerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Wrapping2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    639,
                ))
                .0,
            ),
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                639,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                639,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGraphReducerTestWrapping2Test>(
                    TestFactoryImpl::<GraphReducerTestWrapping2Test>::new_graph_reducer_test_wrapping2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GraphReducerTestWrapping2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GRAPH_REDUCER_TEST_WRAPPING2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphReducerTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: GraphReducerTestWrapping2TestVtable {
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
pub struct GraphReducerTestForwarding1Test {
    pub base: GraphReducerTest,
}

rt::derives!(GraphReducerTestForwarding1Test, base: GraphReducerTest);

impl GraphReducerTestForwarding1Test {
    pub unsafe fn test_body(&self) {
        let n1 = self.graph().new_node_2(OP_A0.p().cast());
        let end = self.graph().new_node_with_node(OP_A1.p().cast(), n1);
        self.graph().set_end(end);
        let mut r = A1Forwarder::new();
        // Tests A1(x) => x
        for _ in 0..3i32 {
            let before = self.graph().node_count();
            self.reduce_graph(r.p().cast());
            expect_eq!(
                before.p(),
                Ptr::to(&mut self.graph().node_count()),
                usize,
                usize,
                c"before",
                c"graph()->NodeCount()",
                c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                673
            );
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpA0".p(), c"n1->op()".p(), Ptr::to(&mut OP_A0.p()), Ptr::to(&mut n1.op())));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            674,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq_5!(
                n1.p(),
                Ptr::to(&mut self.graph().end()),
                c"n1",
                c"graph()->end()",
                c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                675
            );
        }
    }
}

pub static GRAPH_REDUCER_TEST_FORWARDING1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_forwarding1_test_test_info() {
    *GRAPH_REDUCER_TEST_FORWARDING1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GraphReducerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Forwarding1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    662,
                ))
                .0,
            ),
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                662,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                662,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGraphReducerTestForwarding1Test>(
                    TestFactoryImpl::<GraphReducerTestForwarding1Test>::new_graph_reducer_test_forwarding1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GraphReducerTestForwarding1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GRAPH_REDUCER_TEST_FORWARDING1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphReducerTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: GraphReducerTestForwarding1TestVtable {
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
pub struct GraphReducerTestForwarding2Test {
    pub base: GraphReducerTest,
}

rt::derives!(GraphReducerTestForwarding2Test, base: GraphReducerTest);

impl GraphReducerTestForwarding2Test {
    pub unsafe fn test_body(&self) {
        let n1 = self.graph().new_node_2(OP_A0.p().cast());
        let n2 = self.graph().new_node_with_node(OP_A1.p().cast(), n1);
        let n3 = self.graph().new_node_with_node(OP_A1.p().cast(), n1);
        let end = self.graph().new_node_with_2_nodes(OP_A2.p().cast(), n2, n3);
        self.graph().set_end(end);
        let mut r = A1Forwarder::new();
        // Tests reducing A2(A1(x), A1(y)) => A2(x, y).
        for _ in 0..3i32 {
            let before = self.graph().node_count();
            self.reduce_graph(r.p().cast());
            expect_eq!(
                before.p(),
                Ptr::to(&mut self.graph().node_count()),
                usize,
                usize,
                c"before",
                c"graph()->NodeCount()",
                c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                693
            );
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpA0".p(), c"n1->op()".p(), Ptr::to(&mut OP_A0.p()), Ptr::to(&mut n1.op())));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            694,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq_4!(
                n1.p(),
                Ptr::to(&mut end.input_at(0)),
                c"n1",
                c"end->InputAt(0)",
                c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                695
            );
            expect_eq_4!(
                n1.p(),
                Ptr::to(&mut end.input_at(1)),
                c"n1",
                c"end->InputAt(1)",
                c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                696
            );
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpA2".p(), c"end->op()".p(), Ptr::to(&mut OP_A2.p()), Ptr::to(&mut end.op())));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            697,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq!(
                Ptr::to(&mut 0),
                Ptr::to(&mut n2.use_count()),
                i32,
                i32,
                c"0",
                c"n2->UseCount()",
                c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                698
            );
            expect_eq_2!(
                Ptr::to(&mut 0),
                Ptr::to(&mut n3.use_count()),
                i32,
                i32,
                c"0",
                c"n3->UseCount()",
                c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                699
            );
        }
    }
}

pub static GRAPH_REDUCER_TEST_FORWARDING2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_forwarding2_test_test_info() {
    *GRAPH_REDUCER_TEST_FORWARDING2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GraphReducerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Forwarding2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    680,
                ))
                .0,
            ),
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                680,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                680,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGraphReducerTestForwarding2Test>(
                    TestFactoryImpl::<GraphReducerTestForwarding2Test>::new_graph_reducer_test_forwarding2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GraphReducerTestForwarding2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GRAPH_REDUCER_TEST_FORWARDING2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphReducerTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: GraphReducerTestForwarding2TestVtable {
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
pub struct GraphReducerTestForwarding3Test {
    pub base: GraphReducerTest,
}

rt::derives!(GraphReducerTestForwarding3Test, base: GraphReducerTest);

impl GraphReducerTestForwarding3Test {
    pub unsafe fn test_body(&self) {
        // Tests reducing a chain of A1(A1(A1(A1(x)))) => x.
        for i in 0..8i32 {
            let n1 = self.graph().new_node_2(OP_A0.p().cast());
            let mut end = n1;
            for _ in 0..i {
                end = self.graph().new_node_with_node(OP_A1.p().cast(), end);
            }
            self.graph().set_end(end);
            let mut r = A1Forwarder::new();
            for _ in 0..3usize {
                let before = self.graph().node_count();
                self.reduce_graph(r.p().cast());
                expect_eq!(
                    before.p(),
                    Ptr::to(&mut self.graph().node_count()),
                    usize,
                    usize,
                    c"before",
                    c"graph()->NodeCount()",
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                    719
                );
                {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpA0".p(), c"n1->op()".p(), Ptr::to(&mut OP_A0.p()), Ptr::to(&mut n1.op())));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                                720,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                expect_eq_5!(
                    n1.p(),
                    Ptr::to(&mut self.graph().end()),
                    c"n1",
                    c"graph()->end()",
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                    721
                );
            }
        }
    }
}

pub static GRAPH_REDUCER_TEST_FORWARDING3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_forwarding3_test_test_info() {
    *GRAPH_REDUCER_TEST_FORWARDING3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GraphReducerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Forwarding3".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    704,
                ))
                .0,
            ),
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                704,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                704,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGraphReducerTestForwarding3Test>(
                    TestFactoryImpl::<GraphReducerTestForwarding3Test>::new_graph_reducer_test_forwarding3_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GraphReducerTestForwarding3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GRAPH_REDUCER_TEST_FORWARDING3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphReducerTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: GraphReducerTestForwarding3TestVtable {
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
pub struct GraphReducerTestReduceForward1Test {
    pub base: GraphReducerTest,
}

rt::derives!(GraphReducerTestReduceForward1Test, base: GraphReducerTest);

impl GraphReducerTestReduceForward1Test {
    pub unsafe fn test_body(&self) {
        let n1 = self.graph().new_node_2(OP_A0.p().cast());
        let n2 = self.graph().new_node_with_node(OP_A1.p().cast(), n1);
        let n3 = self.graph().new_node_with_node(OP_A1.p().cast(), n1);
        let end = self.graph().new_node_with_2_nodes(OP_A2.p().cast(), n2, n3);
        self.graph().set_end(end);
        let mut r = InPlaceABReducer::new();
        let mut f = B1Forwarder::new();
        // Tests first reducing A => B, then B1(x) => x.
        for _ in 0..3usize {
            let before = self.graph().node_count();
            self.reduce_graph_with_r2(r.p().cast(), f.p().cast());
            expect_eq!(
                before.p(),
                Ptr::to(&mut self.graph().node_count()),
                usize,
                usize,
                c"before",
                c"graph()->NodeCount()",
                c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                741
            );
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpB0".p(), c"n1->op()".p(), Ptr::to(&mut OP_B0.p()), Ptr::to(&mut n1.op())));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            742,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_true!(
                n2.is_dead(),
                c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                c"n2->IsDead()",
                743
            );
            expect_eq_4!(
                n1.p(),
                Ptr::to(&mut end.input_at(0)),
                c"n1",
                c"end->InputAt(0)",
                c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                744
            );
            expect_true!(
                n3.is_dead(),
                c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                c"n3->IsDead()",
                745
            );
            expect_eq_4!(
                n1.p(),
                Ptr::to(&mut end.input_at(0)),
                c"n1",
                c"end->InputAt(0)",
                c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                746
            );
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpB2".p(), c"end->op()".p(), Ptr::to(&mut OP_B2.p()), Ptr::to(&mut end.op())));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            747,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq!(
                Ptr::to(&mut 0),
                Ptr::to(&mut n2.use_count()),
                i32,
                i32,
                c"0",
                c"n2->UseCount()",
                c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                748
            );
            expect_eq_2!(
                Ptr::to(&mut 0),
                Ptr::to(&mut n3.use_count()),
                i32,
                i32,
                c"0",
                c"n3->UseCount()",
                c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                749
            );
        }
    }
}

pub static GRAPH_REDUCER_TEST_REDUCE_FORWARD1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_reduce_forward1_test_test_info() {
    *GRAPH_REDUCER_TEST_REDUCE_FORWARD1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GraphReducerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ReduceForward1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    727,
                ))
                .0,
            ),
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                727,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                727,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGraphReducerTestReduceForward1Test>(
                    TestFactoryImpl::<GraphReducerTestReduceForward1Test>::new_graph_reducer_test_reduce_forward1_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GraphReducerTestReduceForward1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GRAPH_REDUCER_TEST_REDUCE_FORWARD1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GraphReducerTestReduceForward1TestVtable {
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
pub struct GraphReducerTestSorter1Test {
    pub base: GraphReducerTest,
}

rt::derives!(GraphReducerTestSorter1Test, base: GraphReducerTest);

impl GraphReducerTestSorter1Test {
    pub unsafe fn test_body(&self) {
        let mut r = AB2Sorter::new();
        for i in 0..6i32 {
            let n1 = self.graph().new_node_2(OP_A0.p().cast());
            let n2 = self.graph().new_node_with_node(OP_A1.p().cast(), n1);
            let n3 = self.graph().new_node_with_node(OP_A1.p().cast(), n1);
            let mut end: Ptr<Node> = Ptr::null(); // Initialize to please the compiler.
            if i == 0 {
                end = self.graph().new_node_with_2_nodes(OP_A2.p().cast(), n2, n3);
            }
            if i == 1 {
                end = self.graph().new_node_with_2_nodes(OP_A2.p().cast(), n3, n2);
            }
            if i == 2 {
                end = self.graph().new_node_with_2_nodes(OP_A2.p().cast(), n2, n1);
            }
            if i == 3 {
                end = self.graph().new_node_with_2_nodes(OP_A2.p().cast(), n1, n2);
            }
            if i == 4 {
                end = self.graph().new_node_with_2_nodes(OP_A2.p().cast(), n3, n1);
            }
            if i == 5 {
                end = self.graph().new_node_with_2_nodes(OP_A2.p().cast(), n1, n3);
            }
            self.graph().set_end(end);
            let before = self.graph().node_count();
            self.reduce_graph(r.p().cast());
            expect_eq!(
                before.p(),
                Ptr::to(&mut self.graph().node_count()),
                usize,
                usize,
                c"before",
                c"graph()->NodeCount()",
                c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                773
            );
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpA0".p(), c"n1->op()".p(), Ptr::to(&mut OP_A0.p()), Ptr::to(&mut n1.op())));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            774,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpA1".p(), c"n2->op()".p(), Ptr::to(&mut OP_A1.p()), Ptr::to(&mut n2.op())));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            775,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpA1".p(), c"n3->op()".p(), Ptr::to(&mut OP_A1.p()), Ptr::to(&mut n3.op())));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            776,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpA2".p(), c"end->op()".p(), Ptr::to(&mut OP_A2.p()), Ptr::to(&mut end.op())));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            777,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq_4!(
                end.p(),
                Ptr::to(&mut self.graph().end()),
                c"end",
                c"graph()->end()",
                c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                778
            );
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_u32_u32(c"end->InputAt(0)->id()".p(), c"end->InputAt(1)->id()".p(), Ptr::to(&mut end.input_at(0).id()), Ptr::to(&mut end.input_at(1).id())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                        779,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
    }
}

pub static GRAPH_REDUCER_TEST_SORTER1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_sorter1_test_test_info() {
    *GRAPH_REDUCER_TEST_SORTER1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GraphReducerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Sorter1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    754,
                ))
                .0,
            ),
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                754,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                754,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGraphReducerTestSorter1Test>(
                    TestFactoryImpl::<GraphReducerTestSorter1Test>::new_graph_reducer_test_sorter1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GraphReducerTestSorter1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GRAPH_REDUCER_TEST_SORTER1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphReducerTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: GraphReducerTestSorter1TestVtable {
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

/// Generate a node graph with the given permutations.
pub unsafe fn gen_dag(graph: Ptr<TFGraph>, p3: Ptr<i32>, p2: Ptr<i32>, p1: Ptr<i32>) {
    let level4 = graph.new_node_2(OP_A0.p().cast());
    let mut level3: [Ptr<Node>; 2] =
        [graph.new_node_with_node(OP_A1.p().cast(), level4), graph.new_node_with_node(OP_A1.p().cast(), level4)];
    let mut level2: [Ptr<Node>; 4] = [
        graph.new_node_with_node(OP_A1.p().cast(), *level3.p().cast::<Ptr<Node>>().offset(*p3.add(0) as isize)),
        graph.new_node_with_node(OP_A1.p().cast(), *level3.p().cast::<Ptr<Node>>().offset(*p3.add(1) as isize)),
        graph.new_node_with_node(OP_A1.p().cast(), *level3.p().cast::<Ptr<Node>>().offset(*p3.add(0) as isize)),
        graph.new_node_with_node(OP_A1.p().cast(), *level3.p().cast::<Ptr<Node>>().offset(*p3.add(1) as isize)),
    ];
    let mut level1: [Ptr<Node>; 2] = [
        graph.new_node_with_2_nodes(
            OP_A2.p().cast(),
            *level2.p().cast::<Ptr<Node>>().offset(*p2.add(0) as isize),
            *level2.p().cast::<Ptr<Node>>().offset(*p2.add(1) as isize),
        ),
        graph.new_node_with_2_nodes(
            OP_A2.p().cast(),
            *level2.p().cast::<Ptr<Node>>().offset(*p2.add(2) as isize),
            *level2.p().cast::<Ptr<Node>>().offset(*p2.add(3) as isize),
        ),
    ];
    let end = graph.new_node_with_2_nodes(
        OP_A2.p().cast(),
        *level1.p().cast::<Ptr<Node>>().offset(*p1.add(0) as isize),
        *level1.p().cast::<Ptr<Node>>().offset(*p1.add(1) as isize),
    );
    graph.set_end(end);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTestSortForwardReduceTest {
    pub base: GraphReducerTest,
}

rt::derives!(GraphReducerTestSortForwardReduceTest, base: GraphReducerTest);

impl GraphReducerTestSortForwardReduceTest {
    pub unsafe fn test_body(&self) {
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
                            if *p2.p().cast::<i32>().offset(z as isize) == -1 {
                                if p == 0 {
                                    *p2.p().cast::<i32>().offset(z as isize).m() = d - 1;
                                }
                                p = p.wrapping_sub(1);
                            }
                        }
                        n = n / d;
                        d -= 1;
                    }
                    gen_dag(self.graph(), p3.p().cast(), p2.p().cast(), p1.p().cast());
                    let mut r1 = AB2Sorter::new();
                    let mut r2 = A1Forwarder::new();
                    let mut r3 = InPlaceABReducer::new();
                    self.reduce_graph_with_r2_and_r3(r1.p().cast(), r2.p().cast(), r3.p().cast());
                    let end = self.graph().end();
                    {
                        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpB2".p(), c"end->op()".p(), Ptr::to(&mut OP_B2.p()), Ptr::to(&mut end.op())));
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                                    836,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    }
                    let n1 = end.input_at(0);
                    let n2 = end.input_at(1);
                    expect_ne!(
                        n1.p(),
                        n2.p(),
                        Node,
                        c"n1",
                        c"n2",
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                        839
                    );
                    {
                        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_u32_u32(c"n1->id()".p(), c"n2->id()".p(), Ptr::to(&mut n1.id()), Ptr::to(&mut n2.id())));
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                                    840,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    }
                    {
                        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpB2".p(), c"n1->op()".p(), Ptr::to(&mut OP_B2.p()), Ptr::to(&mut n1.op())));
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                                    841,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    }
                    {
                        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpB2".p(), c"n2->op()".p(), Ptr::to(&mut OP_B2.p()), Ptr::to(&mut n2.op())));
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                                    842,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    }
                    let n4 = n1.input_at(0);
                    {
                        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpB0".p(), c"n4->op()".p(), Ptr::to(&mut OP_B0.p()), Ptr::to(&mut n4.op())));
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                                    844,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    }
                    expect_eq_4!(
                        n4.p(),
                        Ptr::to(&mut n1.input_at(1)),
                        c"n4",
                        c"n1->InputAt(1)",
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                        845
                    );
                    expect_eq_4!(
                        n4.p(),
                        Ptr::to(&mut n2.input_at(0)),
                        c"n4",
                        c"n2->InputAt(0)",
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                        846
                    );
                    expect_eq_5!(
                        n4.p(),
                        Ptr::to(&mut n2.input_at(1)),
                        c"n4",
                        c"n2->InputAt(1)",
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                        847
                    );
                }
            }
        }
    }
}

pub static GRAPH_REDUCER_TEST_SORT_FORWARD_REDUCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_sort_forward_reduce_test_test_info() {
    *GRAPH_REDUCER_TEST_SORT_FORWARD_REDUCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GraphReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SortForwardReduce".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 807)).0), get_type_id_graph_reducer_test(), SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), 807), SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(), 807), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGraphReducerTestSortForwardReduceTest>(TestFactoryImpl::<GraphReducerTestSortForwardReduceTest>::new_graph_reducer_test_sort_forward_reduce_test())).0).release().cast())
    };
}

impl GraphReducerTestSortForwardReduceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GRAPH_REDUCER_TEST_SORT_FORWARD_REDUCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GraphReducerTestSortForwardReduceTestVtable {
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
pub struct GraphReducerTestOrderTest {
    pub base: GraphReducerTest,
}

rt::derives!(GraphReducerTestOrderTest, base: GraphReducerTest);

impl GraphReducerTestOrderTest {
    pub unsafe fn test_body(&self) {
        // Test that the order of reducers doesn't matter, as they should be
        // rerun for changed nodes.
        for i in 0..2i32 {
            let n1 = self.graph().new_node_2(OP_A0.p().cast());
            let end = self.graph().new_node_with_node(OP_A1.p().cast(), n1);
            self.graph().set_end(end);
            let mut abr = InPlaceABReducer::new();
            let mut bcr = InPlaceBCReducer::new();
            // Tests A* => C* with in-place updates.
            for _ in 0..3usize {
                let before = self.graph().node_count();
                if i == 0 {
                    self.reduce_graph_with_r2(abr.p().cast(), bcr.p().cast());
                } else {
                    self.reduce_graph_with_r2(bcr.p().cast(), abr.p().cast());
                }
                expect_eq!(
                    before.p(),
                    Ptr::to(&mut self.graph().node_count()),
                    usize,
                    usize,
                    c"before",
                    c"graph()->NodeCount()",
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                    874
                );
                {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpC0".p(), c"n1->op()".p(), Ptr::to(&mut OP_C0.p()), Ptr::to(&mut n1.op())));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                                875,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<TestOperator, Operator>(c"&kOpC1".p(), c"end->op()".p(), Ptr::to(&mut OP_C1.p()), Ptr::to(&mut end.op())));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                                876,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                expect_eq_5!(
                    n1.p(),
                    Ptr::to(&mut end.input_at(0)),
                    c"n1",
                    c"end->InputAt(0)",
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc",
                    877
                );
            }
        }
    }
}

pub static GRAPH_REDUCER_TEST_ORDER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_graph_reducer_test_order_test_test_info() {
    *GRAPH_REDUCER_TEST_ORDER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GraphReducerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Order".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    854,
                ))
                .0,
            ),
            get_type_id_graph_reducer_test(),
            SuiteApiResolver::<GraphReducerTest>::get_set_up_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                854,
            ),
            SuiteApiResolver::<GraphReducerTest>::get_tear_down_case_or_suite_graph_reducer_test(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".p(),
                854,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGraphReducerTestOrderTest>(
                    TestFactoryImpl::<GraphReducerTestOrderTest>::new_graph_reducer_test_order_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GraphReducerTestOrderTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GRAPH_REDUCER_TEST_ORDER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphReducerTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: GraphReducerTestOrderTestVtable {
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
