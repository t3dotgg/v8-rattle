// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/value-numbering-reducer-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrValueNumberingReducerTestAllInputsAreCheckedTest,
    UniquePtrValueNumberingReducerTestDeadNodesAreNeverReturnedTest,
    UniquePtrValueNumberingReducerTestOnlyEliminatableNodesAreReducedTest,
    UniquePtrValueNumberingReducerTestOperatorEqualityNotIdentityTest,
    UniquePtrValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTest,
    UniquePtrValueNumberingReducerTestWontReplaceNodeWithItselfTest, allocator, make_unique,
};
use crate::lib::ostream::ostream;
use crate::lib::string::string;
use crate::src::base::flags::Flags;
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::{Operator, OperatorProperty, PrintVerbosity};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::value_numbering_reducer::ValueNumberingReducer;
use crate::src::zone::zone::ZoneObject;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_value_numbering_reducer_test;
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true, expect_eq_4, expect_eq_5, expect_false,
    expect_false_2, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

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
        value_in: usize,
        value_out: usize,
    ) {
        Operator::construct(self, opcode, properties, c"TestOp".p(), value_in, 0, 0, value_out, 0, 0);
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

pub static OP0: rt::Late<TestOperator> = rt::Late::zeroed();

pub unsafe fn start_op0() {
    OP0.start().construct(
        0,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Idempotent),
        0,
        1,
    );
}

pub static OP1: rt::Late<TestOperator> = rt::Late::zeroed();

pub unsafe fn start_op1() {
    OP1.start().construct(
        1,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Idempotent),
        1,
        1,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTest {
    pub base: TestWithZone,
    pub graph: TFGraph,
    pub reducer: ValueNumberingReducer,
}

rt::derives!(ValueNumberingReducerTest, base: TestWithZone);

impl ValueNumberingReducerTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(VALUE_NUMBERING_REDUCER_TEST_VTABLE));
        self.reducer.destroy();
        TestWithZone::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(VALUE_NUMBERING_REDUCER_TEST_VTABLE));
        self.graph.construct(self.zone());
        self.reducer.construct(self.zone(), self.graph().zone());
    }

    #[inline]
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction { self.reducer.reduce(node) }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.graph.p() }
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
        type_info: ptr::null(),
        slots: ValueNumberingReducerTestVtable {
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
pub struct ValueNumberingReducerTestAllInputsAreCheckedTest {
    pub base: ValueNumberingReducerTest,
}

rt::derives!(ValueNumberingReducerTestAllInputsAreCheckedTest, base: ValueNumberingReducerTest);

impl ValueNumberingReducerTestAllInputsAreCheckedTest {
    pub unsafe fn test_body(&self) {
        let na = self.graph().new_node_2(OP0.p().cast());
        let nb = self.graph().new_node_2(OP0.p().cast());
        let n1 = self.graph().new_node_with_node(OP1.p().cast(), na);
        let n2 = self.graph().new_node_with_node(OP1.p().cast(), nb);
        expect_false!(
            self.reduce(n1).changed(),
            c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc",
            c"Reduce(n1).Changed()",
            52
        );
        expect_false_2!(
            self.reduce(n2).changed(),
            c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc",
            c"Reduce(n2).Changed()",
            53
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ValueNumberingReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllInputsAreChecked".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 47)).0), get_type_id_value_numbering_reducer_test(), SuiteApiResolver::<ValueNumberingReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".p(), 47), SuiteApiResolver::<ValueNumberingReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".p(), 47), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrValueNumberingReducerTestAllInputsAreCheckedTest>(TestFactoryImpl::<ValueNumberingReducerTestAllInputsAreCheckedTest>::new_value_numbering_reducer_test_all_inputs_are_checked_test())).0).release().cast())
    };
}

impl ValueNumberingReducerTestAllInputsAreCheckedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ValueNumberingReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(VALUE_NUMBERING_REDUCER_TEST_ALL_INPUTS_ARE_CHECKED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ValueNumberingReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ValueNumberingReducerTestAllInputsAreCheckedTestVtable {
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
pub struct ValueNumberingReducerTestDeadNodesAreNeverReturnedTest {
    pub base: ValueNumberingReducerTest,
}

rt::derives!(ValueNumberingReducerTestDeadNodesAreNeverReturnedTest, base: ValueNumberingReducerTest);

impl ValueNumberingReducerTestDeadNodesAreNeverReturnedTest {
    pub unsafe fn test_body(&self) {
        let n0 = self.graph().new_node_2(OP0.p().cast());
        let n1 = self.graph().new_node_with_node(OP1.p().cast(), n0);
        expect_false!(
            self.reduce(n1).changed(),
            c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc",
            c"Reduce(n1).Changed()",
            60
        );
        n1.kill();
        expect_false_2!(
            self.reduce(self.graph().new_node_with_node(OP1.p().cast(), n0)).changed(),
            c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc",
            c"Reduce(graph()->NewNode(&kOp1, n0)).Changed()",
            62
        );
    }
}

pub static VALUE_NUMBERING_REDUCER_TEST_DEAD_NODES_ARE_NEVER_RETURNED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_value_numbering_reducer_test_dead_nodes_are_never_returned_test_test_info() {
    *VALUE_NUMBERING_REDUCER_TEST_DEAD_NODES_ARE_NEVER_RETURNED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ValueNumberingReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeadNodesAreNeverReturned".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 57)).0), get_type_id_value_numbering_reducer_test(), SuiteApiResolver::<ValueNumberingReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".p(), 57), SuiteApiResolver::<ValueNumberingReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".p(), 57), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrValueNumberingReducerTestDeadNodesAreNeverReturnedTest>(TestFactoryImpl::<ValueNumberingReducerTestDeadNodesAreNeverReturnedTest>::new_value_numbering_reducer_test_dead_nodes_are_never_returned_test())).0).release().cast())
    };
}

impl ValueNumberingReducerTestDeadNodesAreNeverReturnedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ValueNumberingReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(VALUE_NUMBERING_REDUCER_TEST_DEAD_NODES_ARE_NEVER_RETURNED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ValueNumberingReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ValueNumberingReducerTestDeadNodesAreNeverReturnedTestVtable {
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
pub struct ValueNumberingReducerTestOnlyEliminatableNodesAreReducedTest {
    pub base: ValueNumberingReducerTest,
}

rt::derives!(ValueNumberingReducerTestOnlyEliminatableNodesAreReducedTest, base: ValueNumberingReducerTest);

impl ValueNumberingReducerTestOnlyEliminatableNodesAreReducedTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            op = TestOperator::construct(
                0,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                0,
                1
            )
        );
        let n0 = self.graph().new_node_2(op.cast());
        let n1 = self.graph().new_node_2(op.cast());
        expect_false!(
            self.reduce(n0).changed(),
            c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc",
            c"Reduce(n0).Changed()",
            70
        );
        expect_false_2!(
            self.reduce(n1).changed(),
            c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc",
            c"Reduce(n1).Changed()",
            71
        );
    }
}

pub static VALUE_NUMBERING_REDUCER_TEST_ONLY_ELIMINATABLE_NODES_ARE_REDUCED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_value_numbering_reducer_test_only_eliminatable_nodes_are_reduced_test_test_info() {
    *VALUE_NUMBERING_REDUCER_TEST_ONLY_ELIMINATABLE_NODES_ARE_REDUCED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ValueNumberingReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"OnlyEliminatableNodesAreReduced".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 66)).0), get_type_id_value_numbering_reducer_test(), SuiteApiResolver::<ValueNumberingReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".p(), 66), SuiteApiResolver::<ValueNumberingReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".p(), 66), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrValueNumberingReducerTestOnlyEliminatableNodesAreReducedTest>(TestFactoryImpl::<ValueNumberingReducerTestOnlyEliminatableNodesAreReducedTest>::new_value_numbering_reducer_test_only_eliminatable_nodes_are_reduced_test())).0).release().cast())
    };
}

impl ValueNumberingReducerTestOnlyEliminatableNodesAreReducedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ValueNumberingReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(VALUE_NUMBERING_REDUCER_TEST_ONLY_ELIMINATABLE_NODES_ARE_REDUCED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ValueNumberingReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ValueNumberingReducerTestOnlyEliminatableNodesAreReducedTestVtable {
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
pub struct ValueNumberingReducerTestOperatorEqualityNotIdentityTest {
    pub base: ValueNumberingReducerTest,
}

rt::derives!(ValueNumberingReducerTestOperatorEqualityNotIdentityTest, base: ValueNumberingReducerTest);

impl ValueNumberingReducerTestOperatorEqualityNotIdentityTest {
    pub unsafe fn test_body(&self) {
        rt::local!(inputs, [Ptr<Node>; MAX_INPUT_COUNT]);
        let mut i: usize = 0;
        while i < rt::len(inputs) {
            let opcode = (MAX_INPUT_COUNT + i) as u16;
            *inputs.cast::<Ptr<Node>>().add(i).m() = self.graph().new_node_2(
                self.zone()
                    .make_test_operator(
                        opcode,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Idempotent),
                        0,
                        1,
                    )
                    .cast(),
            );
            i += 1;
        }
        let mut input_count_i: usize = 0;
        while input_count_i <= rt::len(inputs) {
            let mut input_count_done = false;
            while !input_count_done {
                let input_count = input_count_i;
                while !input_count_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".p(),
                            83,
                            t.shl_i8_array::<12>(Ptr::new(rt::literal(b"input_count\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(input_count),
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
                            let n1 = self.graph().new_node_with_input_count(
                                op1.cast(),
                                input_count as i32,
                                inputs.cast(),
                                false,
                            );
                            let r1 = self.reduce(n1);
                            expect_false!(
                                r1.changed(),
                                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc",
                                c"r1.Changed()",
                                88
                            );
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
                            let n2 = self.graph().new_node_with_input_count(
                                op2.cast(),
                                input_count as i32,
                                inputs.cast(),
                                false,
                            );
                            let r2 = self.reduce(n2);
                            expect_true!(
                                r2.changed(),
                                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc",
                                c"r2.Changed()",
                                94
                            );
                            expect_eq_5!(
                                n1.p(),
                                Ptr::to(&mut r2.replacement()),
                                c"n1",
                                c"r2.replacement()",
                                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc",
                                95
                            );
                        }
                        input_count_done = true;
                    }
                }
            }
            input_count_i += 1;
        }
    }
}

pub static VALUE_NUMBERING_REDUCER_TEST_OPERATOR_EQUALITY_NOT_IDENTITY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_value_numbering_reducer_test_operator_equality_not_identity_test_test_info() {
    *VALUE_NUMBERING_REDUCER_TEST_OPERATOR_EQUALITY_NOT_IDENTITY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ValueNumberingReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"OperatorEqualityNotIdentity".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 75)).0), get_type_id_value_numbering_reducer_test(), SuiteApiResolver::<ValueNumberingReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".p(), 75), SuiteApiResolver::<ValueNumberingReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".p(), 75), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrValueNumberingReducerTestOperatorEqualityNotIdentityTest>(TestFactoryImpl::<ValueNumberingReducerTestOperatorEqualityNotIdentityTest>::new_value_numbering_reducer_test_operator_equality_not_identity_test())).0).release().cast())
    };
}

pub const MAX_INPUT_COUNT: usize = 16;

impl ValueNumberingReducerTestOperatorEqualityNotIdentityTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ValueNumberingReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(VALUE_NUMBERING_REDUCER_TEST_OPERATOR_EQUALITY_NOT_IDENTITY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ValueNumberingReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ValueNumberingReducerTestOperatorEqualityNotIdentityTestVtable {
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
pub struct ValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTest {
    pub base: ValueNumberingReducerTest,
}

rt::derives!(ValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTest, base: ValueNumberingReducerTest);

impl ValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTest {
    pub unsafe fn test_body(&self) {
        rt::local!(inputs, [Ptr<Node>; TEST_BODY_MAX_INPUT_COUNT]);
        let mut i: usize = 0;
        while i < rt::len(inputs) {
            let opcode = (2 + i) as u16;
            *inputs.cast::<Ptr<Node>>().add(i).m() = self.graph().new_node_2(
                self.zone()
                    .make_test_operator(
                        opcode,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Idempotent),
                        0,
                        1,
                    )
                    .cast(),
            );
            i += 1;
        }
        let mut input_count_i: usize = 0;
        while input_count_i <= rt::len(inputs) {
            let mut input_count_done = false;
            while !input_count_done {
                let input_count = input_count_i;
                while !input_count_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".p(),
                            108,
                            t.shl_i8_array::<12>(Ptr::new(rt::literal(b"input_count\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(input_count),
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
                            let n = self.graph().new_node_with_input_count(
                                op1.cast(),
                                input_count as i32,
                                inputs.cast(),
                                false,
                            );
                            let mut r = self.reduce(n);
                            expect_false!(
                                r.changed(),
                                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc",
                                c"r.Changed()",
                                112
                            );
                            r = self.reduce(self.graph().new_node_with_input_count(
                                op1.cast(),
                                input_count as i32,
                                inputs.cast(),
                                false,
                            ));
                            assert_true!(
                                r.changed(),
                                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc",
                                c"r.Changed()",
                                115
                            );
                            expect_eq_4!(
                                n.p(),
                                Ptr::to(&mut r.replacement()),
                                c"n",
                                c"r.replacement()",
                                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc",
                                116
                            );
                            r = self.reduce(self.graph().new_node_with_input_count(
                                op1.cast(),
                                input_count as i32,
                                inputs.cast(),
                                false,
                            ));
                            assert_true!(
                                r.changed(),
                                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc",
                                c"r.Changed()",
                                119
                            );
                            expect_eq_5!(
                                n.p(),
                                Ptr::to(&mut r.replacement()),
                                c"n",
                                c"r.replacement()",
                                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc",
                                120
                            );
                        }
                        input_count_done = true;
                    }
                }
            }
            input_count_i += 1;
        }
    }
}

pub static VALUE_NUMBERING_REDUCER_TEST_SUBSEQUENT_REDUCTIONS_YIELD_THE_SAME_NODE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_value_numbering_reducer_test_subsequent_reductions_yield_the_same_node_test_test_info() {
    *VALUE_NUMBERING_REDUCER_TEST_SUBSEQUENT_REDUCTIONS_YIELD_THE_SAME_NODE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ValueNumberingReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubsequentReductionsYieldTheSameNode".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 100)).0), get_type_id_value_numbering_reducer_test(), SuiteApiResolver::<ValueNumberingReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".p(), 100), SuiteApiResolver::<ValueNumberingReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".p(), 100), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTest>(TestFactoryImpl::<ValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTest>::new_value_numbering_reducer_test_subsequent_reductions_yield_the_same_node_test())).0).release().cast())
    };
}

pub const TEST_BODY_MAX_INPUT_COUNT: usize = 16;

impl ValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ValueNumberingReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(VALUE_NUMBERING_REDUCER_TEST_SUBSEQUENT_REDUCTIONS_YIELD_THE_SAME_NODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ValueNumberingReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ValueNumberingReducerTestSubsequentReductionsYieldTheSameNodeTestVtable {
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
pub struct ValueNumberingReducerTestWontReplaceNodeWithItselfTest {
    pub base: ValueNumberingReducerTest,
}

rt::derives!(ValueNumberingReducerTestWontReplaceNodeWithItselfTest, base: ValueNumberingReducerTest);

impl ValueNumberingReducerTestWontReplaceNodeWithItselfTest {
    pub unsafe fn test_body(&self) {
        let n = self.graph().new_node_2(OP0.p().cast());
        expect_false!(
            self.reduce(n).changed(),
            c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc",
            c"Reduce(n).Changed()",
            127
        );
        expect_false_2!(
            self.reduce(n).changed(),
            c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc",
            c"Reduce(n).Changed()",
            128
        );
    }
}

pub static VALUE_NUMBERING_REDUCER_TEST_WONT_REPLACE_NODE_WITH_ITSELF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_value_numbering_reducer_test_wont_replace_node_with_itself_test_test_info() {
    *VALUE_NUMBERING_REDUCER_TEST_WONT_REPLACE_NODE_WITH_ITSELF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ValueNumberingReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"WontReplaceNodeWithItself".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 125)).0), get_type_id_value_numbering_reducer_test(), SuiteApiResolver::<ValueNumberingReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".p(), 125), SuiteApiResolver::<ValueNumberingReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".p(), 125), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrValueNumberingReducerTestWontReplaceNodeWithItselfTest>(TestFactoryImpl::<ValueNumberingReducerTestWontReplaceNodeWithItselfTest>::new_value_numbering_reducer_test_wont_replace_node_with_itself_test())).0).release().cast())
    };
}

impl ValueNumberingReducerTestWontReplaceNodeWithItselfTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ValueNumberingReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(VALUE_NUMBERING_REDUCER_TEST_WONT_REPLACE_NODE_WITH_ITSELF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ValueNumberingReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ValueNumberingReducerTestWontReplaceNodeWithItselfTestVtable {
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
